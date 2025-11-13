use axum::{
    Router,
    routing::{get, post},
};

pub fn create_router() -> Router {
    Router::new()
        .route("/cases", get(get_all_cases).post(create_case))
        .route("/cases/{id}", get(get_case).put(update_case).delete(delete_case))
}

async fn get_all_cases() -> &'static str {
    "Getting all cases"
}

async fn create_case() -> &'static str {
    "Creating a case"
}

async fn get_case() -> &'static str {
    "Getting a single case"
}

async fn update_case() -> &'static str {
    "Updating a case"
}

async fn delete_case() -> &'static str {
    "Deleting a case"
}
