use axum::{
    extract::State,
    http::{
        header::{HeaderValue, CONTENT_TYPE},
        HeaderMap,
    },
    response::{Html, IntoResponse, Response},
};

use crate::layout::page;
use crate::AppState;

fn render(state: &AppState, active: &str, title: &str, content: &str) -> Html<String> {
    Html(page(&state.config.app.name, active, title, content))
}

pub async fn home(State(state): State<AppState>) -> Html<String> {
    let content = "<section class=\"hero\">\
         <h1>Welcome home, Dad.</h1>\
         <p>Everything your family wants to remember, in one place.</p>\
         </section>\
         <section class=\"grid\">\
         <a class=\"card\" href=\"/search\"><h2>Search</h2><p>Ask about anything or look up a memory.</p></a>\
         <a class=\"card\" href=\"/photos\"><h2>Photos</h2><p>Browse the family photo library.</p></a>\
         <a class=\"card\" href=\"/documents\"><h2>Documents</h2><p>Letters, papers, and files.</p></a>\
         <a class=\"card\" href=\"/contacts\"><h2>Contacts</h2><p>People we want to remember.</p></a>\
         <a class=\"card\" href=\"/finance\"><h2>Finance</h2><p>Receipts and household accounts.</p></a>\
         <a class=\"card\" href=\"/upload\"><h2>Upload</h2><p>Add something new to the brain.</p></a>\
         </section>".to_string();
    render(&state, "home", "Home", &content)
}

pub async fn search(State(state): State<AppState>) -> Html<String> {
    let content = "<section><h1>Search</h1><p>Search will live here.</p></section>".to_string();
    render(&state, "search", "Search", &content)
}

pub async fn photos(State(state): State<AppState>) -> Html<String> {
    let content =
        "<section><h1>Photos</h1><p>The photo library will live here.</p></section>".to_string();
    render(&state, "photos", "Photos", &content)
}

pub async fn documents(State(state): State<AppState>) -> Html<String> {
    let content =
        "<section><h1>Documents</h1><p>Your documents will live here.</p></section>".to_string();
    render(&state, "documents", "Documents", &content)
}

pub async fn contacts(State(state): State<AppState>) -> Html<String> {
    let content =
        "<section><h1>Contacts</h1><p>Your contacts will live here.</p></section>".to_string();
    render(&state, "contacts", "Contacts", &content)
}

pub async fn finance(State(state): State<AppState>) -> Html<String> {
    let content = "<section><h1>Finance</h1><p>Receipts and accounts will live here.</p></section>"
        .to_string();
    render(&state, "finance", "Finance", &content)
}

pub async fn upload(State(state): State<AppState>) -> Html<String> {
    let content = "<section><h1>Upload</h1><p>Drop files here to add them to your family brain.</p></section>".to_string();
    render(&state, "upload", "Upload", &content)
}

pub async fn style_css() -> Response {
    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("text/css"));
    (headers, include_str!("../assets/style.css")).into_response()
}

pub async fn htmx_js() -> Response {
    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("text/javascript"));
    (headers, include_str!("../assets/htmx.min.js")).into_response()
}
