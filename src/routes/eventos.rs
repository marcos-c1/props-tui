use crate::routes::orgaos::*;
use crate::routes::padrao::*;
use reqwest::Error;
use serde::Deserialize;
use std::fmt;

#[derive(Deserialize, Debug)]
pub struct LocalCamara {
    nome: Option<String>,
    predio: Option<String>,
    sala: Option<String>,
    andar: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct EventoById {
    id: u32,
    uri: String,
    data_hora_inicio: String,
    data_hora_fim: Option<String>,
    situacao: String,
    descricao_tipo: String,
    descricao: String,
    local_externo: Option<String>,
    orgaos: Vec<Orgao>,
    local_camara: LocalCamara,
    url_registro: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Evento {
    id: u32,
    uri: String,
    dataHoraInicio: String,
    data_hora_fim: Option<String>,
    situacao: String,
    descricao_tipo: String,
    descricao: String,
    local_externo: Option<String>,
    orgaos: Vec<Orgao>,
    local_camara: LocalCamara,
    url_registro: Option<String>,
}

impl std::fmt::Display for Evento {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Evento: {}\nTipo: {}\nSituação: {}\nData: {}",
            self.descricao, self.descricao_tipo, self.situacao, self.dataHoraInicio
        )
    }
}

impl std::fmt::Display for EventoById {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Evento: {}\nTipo: {}\nSituação: {}\nData: {}",
            self.descricao, self.descricao_tipo, self.situacao, self.data_hora_inicio
        )
    }
}

pub async fn get_eventos() -> Result<ResponseArray<Evento>, Error> {
    let url = format!("{}/{}", CD_URL, "eventos");
    let resp = reqwest::get(url).await?;
    let eventos: ResponseArray<Evento> = resp.json::<ResponseArray<Evento>>().await?;

    Ok(eventos)
}

pub async fn get_evento_by_id(id: u32) -> Result<ResponseObject<EventoById>, Error> {
    let url = format!("{}/eventos/{}", CD_URL, id);
    let resp = reqwest::get(url).await?;
    let evento: ResponseObject<EventoById> = resp.json::<ResponseObject<EventoById>>().await?;
    Ok(evento)
}

#[tokio::test]
async fn test_evento() {
    let evento = get_evento_by_id(82678).await.unwrap();
    assert_eq!(
        evento.dados.descricao,
        "Homenagem ao Ano Cultural Brasil-China 2026, à Imigração Chinesa no Brasil e às Relações Diplomáticas entre Brasil e China\r\n Homenagem ao Dia Nacional da Imigração Chinesa"
    );
}

#[tokio::test]
async fn test_eventos() {
    let eventos = get_eventos().await.unwrap();
    assert!(eventos.dados.len() > 0);
}
