use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Category, Comment, Post, PostPolicy, PostStatus, Tag, User};
use crate::support::Summary;

#[laravel::query]
#[derive(Serialize)]
pub struct PostFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
    pub category: Option<String>,
    pub tag: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PostForm {
    #[validate(required, max_length(150))]
    pub title: String,
    #[validate(required, max_length(10000))]
    pub body: String,
    #[validate(required, exists(Category::id))]
    pub category_id: i64,
    pub status: PostStatus,
    #[serde(default)]
    #[validate(bail, max_items(10), each(exists(Tag::id)))]
    pub tag_ids: Vec<i64>,
}

#[derive(Serialize)]
struct PostCard {
    summary: Summary,
    post: Post,
}

pub async fn index(Query(filters): Query<PostFilters>) -> laravel::Result<Page> {
    let posts = Post::query()
        .filter(Post::is_published())
        .when_some(filters.search.as_deref(), |query, term| {
            query.filter(Post::matches(term) | Post::user.exists_where(User::name.contains(term)))
        })
        .when_some(filters.category.as_deref(), |query, slug| {
            query.has_where(Post::category, Category::slug.eq(slug))
        })
        .when_some(filters.tag.as_deref(), |query, slug| {
            query.has_where(Post::tags, Tag::slug.eq(slug))
        })
        .with((Post::user, Post::category, Post::tags))
        .with_count(Post::comments)
        .order_by(Post::created_at.desc())
        .order_by(Post::id.desc())
        .paginate(6)
        .await?
        .appends(&filters)
        .map(|post| PostCard {
            summary: Summary::of(&post),
            post,
        });

    let categories = Category::query()
        .with_count(Category::posts.query(|posts| posts.filter(Post::is_published())))
        .order_by(Category::name)
        .get()
        .await?;
    let tags = Tag::query().order_by(Tag::name).get().await?;

    Ok(inertia::render("Posts/Index", props! { posts, categories, tags, filters }))
}

pub async fn show(auth: Auth<User>, post: Post) -> laravel::Result<Page> {
    let is_author = auth.id().await?.is_some_and(|id| id == post.user_id);

    if post.is_draft() && !is_author {
        laravel::abort!(404);
    }

    let post = Post::query()
        .with((Post::user, Post::category, Post::tags))
        .with(Post::comments.query(|comments| comments.order_by(Comment::id.desc())).with(Comment::user))
        .find_or_fail(post.id)
        .await?;
    let summary = Summary::of(&post);

    Ok(inertia::render("Posts/Show", props! { post, summary, canManage => is_author }))
}

pub async fn create() -> laravel::Result<Page> {
    form_page(None).await
}

pub async fn store(Authenticated(user): Authenticated<User>, Valid(form): Valid<PostForm>) -> laravel::Result<Redirect> {
    let slug = unique_slug(&form.title).await?;
    let post = create!(Post {
        user_id: user.id,
        category_id: form.category_id,
        title: &form.title,
        slug: slug,
        body: &form.body,
        status: form.status,
    })
    .await?;

    post.tags().sync(&form.tag_ids).await?;

    Ok(redirect!(show, &post).with("status", "Post created."))
}

pub async fn edit(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Page> {
    user.authorize(PostPolicy::update, &post).await?;

    let post = Post::query().with(Post::tags).find_or_fail(post.id).await?;

    form_page(Some(post)).await
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut post: Post,
    Valid(form): Valid<PostForm>,
) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::update, &post).await?;

    update!(post {
        category_id: form.category_id,
        title: &form.title,
        body: &form.body,
        status: form.status,
    })
    .await?;
    post.tags().sync(&form.tag_ids).await?;

    Ok(redirect!(show, &post).with("status", "Post updated."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::delete, &post).await?;

    post.delete().await?;

    Ok(redirect!(index).with("status", "Post deleted."))
}

async fn form_page(post: Option<Post>) -> laravel::Result<Page> {
    let categories = Category::query().order_by(Category::name).get().await?;
    let tags = Tag::query().order_by(Tag::name).get().await?;

    Ok(inertia::render("Posts/Form", props! { post, categories, tags }))
}

async fn unique_slug(title: &str) -> laravel::Result<String> {
    let base = match title.slug() {
        slug if slug.is_empty() || slug == "create" => "post".to_owned(),
        slug => slug,
    };
    let mut slug = base.clone();
    let mut suffix = 2;

    while Post::query().filter(Post::slug.eq(&slug)).exists().await? {
        slug = format!("{base}-{suffix}");
        suffix += 1;
    }

    Ok(slug)
}
