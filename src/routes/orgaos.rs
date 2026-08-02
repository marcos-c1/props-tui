use crate::routes::padrao::*;
use reqwest::Error;
use serde::Deserialize;
use std::fmt;

#[derive(Deserialize, Debug)]
pub struct Statusorgao {
    dataHora: String,
    sequencia: u32,
    siglaOrgao: String,
    uriOrgao: String,
    uriUltimoRelator: String,
    regime: String,
    descricaoTramitacao: String,
    codTipoTramitacao: String,
    descricaoSituacao: String,
    codSituacao: u32,
    despacho: String,
    url: String,
    ambito: String,
    apreciacao: String,
}

#[derive(Deserialize, Debug)]
pub struct OrgaoById {
    id: u32,
    uri: String,
    sigla: String,
    nome: String,
    apelido: String,
    codTipoOrgao: u32,
    tipoOrgao: String,
    nomePublicacao: Option<String>,
    nomeResumido: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct Orgao {
    id: u32,
    uri: String,
    sigla: String,
    nome: String,
    apelido: String,
    codTipoOrgao: u32,
    tipoOrgao: String,
    nomePublicacao: Option<String>,
    nomeResumido: Option<String>,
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
