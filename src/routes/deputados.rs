use padrao::*;
use reqwest::Error;
use serde::Deserialize;
use std::fmt;
use utils::padrao::*

#[derive(Deserialize, Debug)]
pub struct Gabinete {
    nome: String,
    predio: String,
    sala: String,
    andar: String,
    telefone: String,
    email: String,
}

#[derive(Deserialize, Debug)]
pub struct SituacaoEleitoral {
    id: u32,
    uri: String,
    nome: String,
    siglaPartido: String,
    uriPartido: Option<String>,
    siglaUf: String,
    idLegislatura: u32,
    urlFoto: String,
    email: Option<String>,
    data: String,
    nomeEleitoral: String,
    gabinete: Gabinete,
    situacao: String,
    condicaoEleitoral: String,
    descricaoStatus: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct DeputadoById {
    id: u32,
    uri: String,
    nomeCivil: String,
    ultimoStatus: SituacaoEleitoral,
    cpf: String,
    sexo: char,
    urlWebsite: Option<String>,
    redeSocial: Option<Vec<String>>,
    dataNascimento: String,
    dataFalescimento: Option<String>,
    ufNascimento: String,
    municipioNascimento: String,
    escolaridade: String,
}

#[derive(Deserialize, Debug)]
pub struct Deputado {
    id: u32,
    uri: String,
    nome: String,
    siglaPartido: String,
    uriPartido: Option<String>,
    siglaUf: String,
    idLegislatura: u32,
    urlFoto: String,
    email: Option<String>,
}

impl std::fmt::Display for Deputado {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Write the desired output directly to the Formatter 'f'
        write!(
            f,
            "Deputado: {} (Partido: {})",
            self.nome, self.siglaPartido
        )
    }
}

impl std::fmt::Display for DeputadoById {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Write the desired output directly to the Formatter 'f'
        write!(
            f,
            "Deputado: {} (Partido: {})",
            self.nomeCivil, self.ultimoStatus.siglaPartido
        )
    }
}

pub async fn get_deputados() -> Result<padrao::ResponseArray<Deputado>, Error> {
    let url = format!("{}/{}", CD_URL, "deputados");
    let resp = reqwest::get(url).await?;
    let deputados: padrao::ResponseArray<Deputado> = resp.json::<ResponseArray<Deputado>>().await?;

    Ok(deputados)
}

pub async fn get_deputado_by_id(id: u32) -> Result<padrao::ResponseObject<DeputadoById>, Error> {
    let url = format!("{}/deputados/{}", CD_URL, id);
    let resp = reqwest::get(url).await?;
    let deputado: padrao::ResponseObject<DeputadoById> =
        resp.json::<padrao::ResponseObject<DeputadoById>>().await?;
    Ok(deputado)
}
