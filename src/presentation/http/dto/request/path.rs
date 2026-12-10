use serde::Deserialize;

#[derive(utoipa::IntoParams, utoipa::ToSchema, Clone, Copy, Debug, Deserialize)]
#[into_params(parameter_in = Path)]
pub struct IdPath {
    pub id: i64,
}
