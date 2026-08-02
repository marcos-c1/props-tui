use serde::Deserialize;

pub const CD_URL: &str = "https://dadosabertos.camara.leg.br/api/v2";

#[derive(Deserialize, Debug)]
pub struct ErrorResponse {
    status: u32,
    title: String,
    detail: String,
    instance: String,
    code: u32,
}

#[derive(Deserialize, Debug)]
pub struct ResponseArray<T> {
    pub dados: Vec<T>,
}

#[derive(Deserialize, Debug)]
pub struct ResponseObject<T> {
    pub dados: T,
}
