use crate::routes::orgaos::*;
use crate::routes::padrao::*;
use reqwest::Error;
use serde::Deserialize;
use std::fmt;

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LiderPartido {
    uri: Option<String>,
    nome: Option<String>,
    sigla_partido: Option<String>,
    uri_partido: Option<String>,
    uf: Option<String>,
    id_legislatura: Option<u32>,
    url_foto: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct StatusPartido {
    data: Option<String>,
    id_legislatura: Option<String>,
    situacao: Option<String>,
    total_posse: Option<String>,
    total_membros: Option<String>,
    uri_membros: Option<String>,
    lider: LiderPartido,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PartidoById {
    id: u32,
    sigla: String,
    nome: String,
    uri: String,
    status: StatusPartido,
    numero_eleitoral: Option<u32>,
    url_logo: Option<String>,
    url_website: Option<String>,
    url_facebook: Option<String>,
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

#[tokio::test]
async fn test_partido() {
    let partido = get_partido_by_id(37902).await.unwrap();
    assert_eq!(partido.dados.nome, "Democracia Cristã");
}

#[tokio::test]
async fn test_partidos() {
    let partidos = get_partidos().await.unwrap();
    assert!(partidos.dados.len() > 0);
}
