use app::mail::ResetYourPassword;
use app::models::User;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_reset_a_forgotten_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password").form([("email", user.email.as_str())]).await.assert_redirect();

    let emails = mail.queued::<ResetYourPassword>();
    assert!(emails[0].has_to(&user.email));
    let url = &emails[0].mailable().url;
    let token = url.split("/reset-password/").nth(1).and_then(|rest| rest.split('?').next()).unwrap();

    app.post("/reset-password")
        .form([
            ("token", token),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to("/login");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_redirect_to("/posts");

    Ok(())
}

#[laravel::test]
async fn unknown_emails_receive_nothing(app: Application) {
    let mail = mail::fake();

    app.post("/forgot-password").form([("email", "nobody@example.com")]).await.assert_redirect();

    mail.assert_nothing_sent();
}
