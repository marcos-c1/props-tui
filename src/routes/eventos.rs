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
pub struct EventoById {
    id: u32,
    uri: String,
    dataHoraInicio: String,
    dataHoraFim: Option<String>,
    situacao: String,
    descricaoTipo: String,
    descricao: String,
    localExterno: Option<String>,
    orgaos: Vec<Orgao>,
    localCamara: LocalCamara,
    urlRegistro: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct Evento {
    id: u32,
    uri: String,
    dataHoraInicio: String,
    dataHoraFim: Option<String>,
    situacao: String,
    descricaoTipo: String,
    descricao: String,
    localExterno: Option<String>,
    orgaos: Vec<Orgao>,
    localCamara: LocalCamara,
    urlRegistro: Option<String>,
}

impl std::fmt::Display for Evento {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Write the desired output directly to the Formatter 'f'
        write!(
            f,
            "Evento: {}\nTipo: {}\nSituação: {}\nData: {}",
            self.descricao, self.descricaoTipo, self.situacao, self.dataHoraInicio
        )
    }
}

impl std::fmt::Display for EventoById {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Write the desired output directly to the Formatter 'f'
        write!(
            f,
            "Evento: {}\nTipo: {}\nSituação: {}\nData: {}",
            self.descricao, self.descricaoTipo, self.situacao, self.dataHoraInicio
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
