//! PHP's `can:manage-users` and `can:manage-catalog` route middleware: a 403 for anyone else.

use laravel::http::{Next, Request, Response, middleware};

use crate::models::User;

#[middleware]
pub async fn can_manage_users(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;
    laravel::abort_unless(user.is_some_and(|user| user.can_manage_users()), 403)?;
    Ok(next.run(request).await)
}

#[middleware]
pub async fn can_manage_catalog(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;
    laravel::abort_unless(user.is_some_and(|user| user.can_manage_catalog()), 403)?;
    Ok(next.run(request).await)
}
