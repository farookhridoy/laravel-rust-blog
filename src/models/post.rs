use laravel::auth::policy;
use laravel::db::Condition;
use laravel::model::{BelongsTo, BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Category, Comment, Tag, User};
use crate::support::Summarize;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PostStatus {
    Draft,
    Published,
}

#[model(route_key = "slug")]
pub struct Post {
    pub id: i64,
    pub user_id: i64,
    pub category_id: i64,
    pub title: String,
    pub slug: String,
    pub body: String,
    pub status: PostStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub category: BelongsTo<Category>,
    #[has_many]
    pub comments: HasMany<Comment>,
    #[belongs_to_many]
    pub tags: BelongsToMany<Tag>,
}

impl Post {
    pub fn is_published() -> Condition {
        Post::status.eq(PostStatus::Published)
    }

    pub fn matches(term: &str) -> Condition {
        Post::title.contains(term) | Post::body.contains(term)
    }

    pub fn is_draft(&self) -> bool {
        match self.status {
            PostStatus::Draft => true,
            PostStatus::Published => false,
        }
    }
}

impl Summarize for Post {
    fn text(&self) -> &str {
        &self.body
    }
}

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub fn update(user: &User, post: &Post) -> bool {
        user.id == post.user_id
    }

    pub fn delete(user: &User, post: &Post) -> bool {
        user.id == post.user_id
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        let title = format!("{} {}", fake.sentence(), fake.unique().number(1..1_000_000));

        create!(Post {
            user: User::factory(),
            category: Category::factory(),
            slug: title.slug(),
            title: title,
            body: fake.paragraph(),
            status: PostStatus::Published,
        })
    }

    pub fn draft(self) -> Self {
        self.state(|post, _| post.status(PostStatus::Draft))
    }
}
