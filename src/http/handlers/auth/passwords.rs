use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::auth::sessions;
use crate::models::User;

#[laravel::query]
pub struct ResetLink {
    #[default]
    pub email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct NewPasswordForm {
    #[validate(required)]
    pub token: String,
    #[validate(required, email)]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

#[laravel::auth::page(reset_password)]
pub async fn edit(Params(token): Params<String>, Query(ResetLink { email }): Query<ResetLink>) -> Page {
    inertia::render("Auth/ResetPassword", props! { token, email })
}

pub async fn update(broker: Passwords<User>, Valid(form): Valid<NewPasswordForm>) -> laravel::Result<Redirect> {
    broker.reset(&form.email, &form.token, &form.password).await?;

    Ok(redirect!(sessions::create).with("status", "Your password has been reset."))
}
