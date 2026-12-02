use laravel::db::seeder;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Category, Post, Tag, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let user = create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    let mut tags = Vec::new();

    for name in ["Rust", "Laravel", "Database"] {
        tags.push(create!(Tag { name: name, slug: name.slug() }).await?);
    }

    for name in ["Tutorials", "News"] {
        let category = create!(Category { name: name, slug: name.slug() }).await?;
        let posts = Post::factory().for_(Post::user, &user).for_(Post::category, &category).count(5).create().await?;

        for post in posts {
            post.tags().attach(&tags[0]).await?;
        }
    }

    Ok(())
}
