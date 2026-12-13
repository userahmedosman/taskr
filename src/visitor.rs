use axum::body::Body;
use axum::extract::{FromRequestParts, Request, State};
use axum::http::{header, HeaderValue};
use axum::http::request::Parts;
use axum::middleware::Next;
use axum::response::Response;
use axum_extra::extract::cookie::{Cookie, SameSite};
use axum_extra::extract::CookieJar;
use uuid::Uuid;
use crate::error::AppError;
use crate::state::AppState;

pub const VISITOR_COOKIE:&str = "visitor";


#[derive(Clone, Copy)]
pub struct Visitor(pub Uuid);

pub async fn identify_visitor(State(state):State<AppState>, mut req: Request, next:Next) -> Response {
    let jar = CookieJar::from_headers(req.headers());

    let existing = jar.get(VISITOR_COOKIE)
        .and_then(|cookie| Uuid::parse_str(cookie.value()).ok());

    let (id, is_new) = match existing {
        Some(id) => {
            (id, false)
        },
        None => {
            (Uuid::new_v4(), true)
        }
    };

    req.extensions_mut().insert(Visitor(id));

    let mut res = next.run(req).await;

    if is_new {
        let cookie = Cookie::build((VISITOR_COOKIE, id.to_string()))
            .http_only(true)
            .same_site(SameSite::Lax)
            .secure(state.cookie_secure)
            .path("/")
            .max_age(time::Duration::days(365))
            .build();

        if let Ok(value) = HeaderValue::from_str(&cookie.to_string()) {
            res.headers_mut().append(header::SET_COOKIE, value);
        }
    }

    res
}

impl<S> FromRequestParts<S> for Visitor where S: Send + Sync{
    type Rejection = AppError;
   async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts.extensions
            .get::<Visitor>()
            .copied()
            .ok_or_else(|| AppError::InternalServerError("Visitor middleware is not installed".to_string()))
    }
}