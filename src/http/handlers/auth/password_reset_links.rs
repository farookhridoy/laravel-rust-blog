use laravel::auth::Passwords;
use laravel::inertia::{self, Page, props};
use laravel::mail;
use laravel::prelude::*;

use crate::http::handlers::auth::passwords;
use crate::mail::ResetYourPassword;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPasswordForm {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
}

pub async fn create() -> Page {
    inertia::render("Auth/ForgotPassword", props! {})
}

pub async fn store(broker: Passwords<User>, Valid(form): Valid<ForgotPasswordForm>) -> laravel::Result<Redirect> {
    broker
        .send_reset_link_with(&form.email, async |user, token| {
            let url = route!(passwords::edit, token = &token, email = &form.email)?;

            mail::to(&user)
                .queue(ResetYourPassword {
                    name: user.name.clone(),
                    url,
                })
                .await
        })
        .await?;

    Ok(Redirect::back().with("status", "If that email has an account, we've sent it a reset link."))
}
