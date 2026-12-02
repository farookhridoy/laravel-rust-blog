use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::auth::{password_reset_links, passwords, registrations, sessions};
use crate::http::handlers::{authors, comments, posts, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/authors", authors::index);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registrations::create);
        route.get("/login", sessions::create);
        route.get("/forgot-password", password_reset_links::create);
        route.get("/reset-password/{token}", passwords::edit);

        route.middleware(Throttle::per_minute(6).bucket("auth")).group(|route| {
            route.post("/register", registrations::store);
            route.post("/login", sessions::store);
            route.post("/forgot-password", password_reset_links::store);
            route.post("/reset-password", passwords::update);
        });
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route.get("/posts/create", posts::create);
        route.post("/posts", posts::store);
        route.get("/posts/{post}/edit", posts::edit);
        route.put("/posts/{post}", posts::update);
        route.delete("/posts/{post}", posts::destroy);
        route.post("/posts/{post}/comments", comments::store);
    });

    route.get("/posts", posts::index);
    route.get("/posts/{post}", posts::show);

    route.fallback(async || laravel::abort(404));
}
