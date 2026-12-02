use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use serde::Serialize;

#[derive(db::FromRow, Serialize)]
pub struct AuthorStats {
    id: i64,
    name: String,
    posts: i64,
}

/// The query builder, for reports that don't map to a single model.
pub async fn index() -> laravel::Result<Page> {
    let authors = db::table("users")
        .join("posts", col("posts.user_id").eq(col("users.id")))
        .filter(col("posts.status").eq("published"))
        .select((col("users.id"), col("users.name"), col("posts.id").count().alias("posts")))
        .group_by(["users.id", "users.name"])
        .order_by(col("posts").desc())
        .order_by("users.id")
        .limit(10)
        .get::<AuthorStats>()
        .await?;

    Ok(inertia::render("Authors/Index", props! { authors }))
}
