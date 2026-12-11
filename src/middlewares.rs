use axum::{
    extract::Request,
    http::HeaderValue,
    response::Response,
    middleware::Next
};
use uuid::Uuid;


pub async fn  request_id(req: Request, next: Next, ) -> Response {
    let id = Uuid::new_v4().to_string();

    let mut res = next.run(req).await;
    res.headers_mut().insert("x-request-id", HeaderValue::from_str(&id).unwrap());

    res
}