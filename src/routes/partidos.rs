use crate::routes::orgaos::*;
use crate::routes::padrao::*;
use reqwest::Error;
use serde::Deserialize;
use std::fmt;

#[derive(Deserialize, Debug)]
pub struct LiderPartido {
    uri: String,
    nome: String,
    siglaPartido: String,
    uriPartido: String,
    uf: String,
    idLegislatura: u32,
    urlFoto: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct StatusPartido {
    data: String,
    idLegislatura: String,
    situacao: String,
    totalPosse: String,
    totalMembros: String,
    uriMembros: String,
    lider: LiderPartido,
}

#[derive(Deserialize, Debug)]
pub struct PartidoById {
    id: u32,
    sigla: String,
    nome: String,
    uri: String,
    status: StatusPartido,
    numeroEleitoral: Option<u32>,
    urlLogo: Option<String>,
    urlWebsite: Option<String>,
    urlFacebook: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct Partido {
    id: u32,
    sigla: String,
    nome: String,
    uri: String,
}

impl std::fmt::Display for Partido {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Write the desired output directly to the Formatter 'f'
        write!(f, "Partido: {}\nNome: {}", self.sigla, self.nome)
    }
}

impl std::fmt::Display for PartidoById {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Write the desired output directly to the Formatter 'f'
        write!(f, "Partido: {}\nNome: {}", self.sigla, self.nome)
    }
}

pub async fn get_partidos() -> Result<ResponseArray<Partido>, Error> {
    let url = format!("{}/{}", CD_URL, "partidos");
    let resp = reqwest::get(url).await?;
    let partidos: ResponseArray<Partido> = resp.json::<ResponseArray<Partido>>().await?;

    Ok(partidos)
}

pub async fn get_partido_by_id(id: u32) -> Result<ResponseObject<PartidoById>, Error> {
    let url = format!("{}/partidos/{}", CD_URL, id);
    let resp = reqwest::get(url).await?;
    let partido: ResponseObject<PartidoById> = resp.json::<ResponseObject<PartidoById>>().await?;
    Ok(partido)
}
