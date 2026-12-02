use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "Reset your blog password")]
pub struct ResetYourPassword {
    pub name: String,
    pub url: String,
}
