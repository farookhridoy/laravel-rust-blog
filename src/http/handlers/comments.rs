use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Post, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CommentForm {
    #[validate(required, max_length(1000))]
    pub body: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    post: Post,
    Valid(form): Valid<CommentForm>,
) -> laravel::Result<Redirect> {
    if post.is_draft() {
        laravel::abort!(404);
    }

    create!(post.comments() { user_id: user.id, body: &form.body }).await?;

    Ok(Redirect::back().with("status", "Comment added."))
}
