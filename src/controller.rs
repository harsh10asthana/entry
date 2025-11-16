use axum::{Json, extract::State, http::StatusCode};
use uuid::Uuid;

use crate::{state::AppState, model::{CreateClient, ClientResponse}};

pub async fn add_client(
    State(state): State<AppState>,
    Json(payload): Json<CreateClient>,
) -> Result<Json<ClientResponse>, (StatusCode, String)> {

    let id = Uuid::new_v4();

    let query = r#"
        INSERT INTO clients (
            id, name, profession, age, income, birth_place, designation
        ) VALUES ($1, $2, $3, $4, $5, $6, $7)
    "#;

    let result = sqlx::query(query)
        .bind(id)
        .bind(&payload.name)
        .bind(&payload.profession)
        .bind(payload.age)
        .bind(payload.income)
        .bind(&payload.birth_place)
        .bind(&payload.designation)
        .execute(&state.pool)
        .await;

    if let Err(err) = result {
        return Err((StatusCode::INTERNAL_SERVER_ERROR, err.to_string()));
    }

    Ok(Json(ClientResponse {
        id,
        name: payload.name,
        profession: payload.profession,
        age: payload.age,
        income: payload.income,
        birth_place: payload.birth_place,
        designation: payload.designation,
    }))
}
