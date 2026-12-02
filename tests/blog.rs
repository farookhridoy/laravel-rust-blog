use app::models::{Category, Post, PostStatus, Tag, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn search_matches_published_posts_only(app: Application) -> laravel::Result<()> {
    let post = Post::factory().state(|post, _| post.title("Learning ownership")).create().await?;
    Post::factory().draft().state(|post, _| post.title("Ownership draft")).create().await?;
    Post::factory().state(|post, _| post.title("Something else").body("Unrelated")).create().await?;

    app.get("/posts?search=ownership")
        .await
        .assert_inertia()
        .component("Posts/Index")
        .has_count("posts.data", 1)
        .equals("posts.data.0.post.id", post.id);

    Ok(())
}

#[laravel::test]
async fn posts_can_be_searched_by_author_and_filtered_by_relationships(app: Application) -> laravel::Result<()> {
    let author = User::factory().state(|user, _| user.name("Grace Hopper")).create().await?;
    let post = Post::factory().for_(Post::user, &author).create().await?;
    let tag = Tag::factory().create().await?;
    post.tags().attach(&tag).await?;
    Post::factory().create().await?;
    let category = Category::find_or_fail(post.category_id).await?;

    app.get(format!("/posts?search=Hopper&category={}&tag={}", category.slug, tag.slug))
        .await
        .assert_inertia()
        .has_count("posts.data", 1)
        .equals("posts.data.0.post.id", post.id);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_create_posts(app: Application) {
    app.post("/posts").form([("title", "Hello")]).await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_create_a_post_with_tags(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = Category::factory().create().await?;
    let tag = Tag::factory().create().await?;

    app.post("/posts")
        .acting_as(&user)
        .form([
            ("title", "Hello World"),
            ("body", "First post."),
            ("category_id", &category.id.to_string()),
            ("status", "published"),
            ("tag_ids[]", &tag.id.to_string()),
        ])
        .await
        .assert_redirect();

    app.assert_database_has("posts", json!({ "slug": "hello-world", "user_id": user.id })).await;
    app.assert_database_has("post_tag", json!({ "tag_id": tag.id })).await;

    app.get("/posts/hello-world").await.assert_inertia().component("Posts/Show");

    Ok(())
}

#[laravel::test]
async fn only_the_author_can_delete_a_post(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let stranger = User::factory().create().await?;

    app.delete(format!("/posts/{}", post.slug)).acting_as(&stranger).await.assert_forbidden();

    app.assert_database_has("posts", json!({ "id": post.id })).await;

    Ok(())
}

#[laravel::test]
async fn drafts_are_hidden_from_guests(app: Application) -> laravel::Result<()> {
    let post = Post::factory().draft().create().await?;
    assert_eq!(post.status, PostStatus::Draft);

    app.get(format!("/posts/{}", post.slug)).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn users_can_comment_on_a_post(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let user = User::factory().create().await?;

    app.post(format!("/posts/{}/comments", post.slug))
        .acting_as(&user)
        .form([("body", "Nice post!")])
        .await
        .assert_redirect();

    app.assert_database_has("comments", json!({ "post_id": post.id, "user_id": user.id })).await;

    Ok(())
}

#[laravel::test]
async fn the_authors_report_counts_published_posts(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    Post::factory().for_(Post::user, &author).count(2).create().await?;
    Post::factory().for_(Post::user, &author).draft().create().await?;

    app.get("/authors").await.assert_inertia().equals("authors.0.posts", 2);

    Ok(())
}
