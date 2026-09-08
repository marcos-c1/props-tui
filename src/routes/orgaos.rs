use crate::routes::padrao::*;
use reqwest::Error;
use serde::Deserialize;
use std::fmt;

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Statusorgao {
    data_hora: String,
    sequencia: u32,
    sigla_orgao: String,
    uri_orgao: String,
    uri_ultimo_relator: String,
    regime: String,
    descricao_tramitacao: String,
    cod_tipo_tramitacao: String,
    descricao_situacao: String,
    cod_situacao: u32,
    despacho: String,
    url: String,
    ambito: String,
    apreciacao: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct OrgaoById {
    id: u32,
    uri: String,
    sigla: String,
    nome: String,
    apelido: String,
    cod_tipo_orgao: u32,
    tipo_orgao: String,
    nome_publicacao: Option<String>,
    nome_resumido: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Orgao {
    id: u32,
    uri: String,
    sigla: String,
    nome: String,
    apelido: String,
    cod_tipo_orgao: u32,
    tipo_orgao: String,
    nome_publicacao: Option<String>,
    nome_resumido: Option<String>,
}

impl std::fmt::Display for Orgao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Orgao: {} - {}", self.sigla, self.nome)
    }
}

impl std::fmt::Display for OrgaoById {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Orgao: {} - {}", self.sigla, self.nome)
    }
}

pub async fn get_orgaos() -> Result<ResponseArray<Orgao>, Error> {
    let url = format!("{}/{}", CD_URL, "orgaos");
    let resp = reqwest::get(url).await?;
    let orgaos: ResponseArray<Orgao> = resp.json::<ResponseArray<Orgao>>().await?;

    Ok(orgaos)
}

pub async fn get_orgao_by_id(id: u32) -> Result<ResponseObject<OrgaoById>, Error> {
    let url = format!("{}/orgaos/{}", CD_URL, id);
    let resp = reqwest::get(url).await?;
    let orgao: ResponseObject<OrgaoById> = resp.json::<ResponseObject<OrgaoById>>().await?;
    Ok(orgao)
}

#[tokio::test]
async fn test_orgao() {
    let orgao = get_orgao_by_id(180).await.unwrap();
    assert_eq!(orgao.dados.apelido, "Plenário");
    assert_eq!(orgao.dados.sigla, "PLEN");
}

#[tokio::test]
async fn test_orgaos() {
    let orgaos = get_orgaos().await.unwrap();
    assert!(orgaos.dados.len() > 0);
}
