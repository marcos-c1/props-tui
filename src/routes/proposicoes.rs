use crate::routes::padrao::*;
use reqwest::Error;
use serde::Deserialize;
use std::fmt;

#[derive(Deserialize, Debug)]
pub struct StatusProposicao {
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
    url: Option<String>,
    ambito: String,
    apreciacao: String,
}

#[derive(Deserialize, Debug)]
pub struct ProposicaoById {
    id: u32,
    uri: String,
    siglaTipo: String,
    codTipo: u32,
    numero: u32,
    ano: u32,
    ementa: String,
    dataApresentacao: String,
    uriOrgaoNumerador: String,
    statusProposicao: StatusProposicao,
    uriAutores: Option<String>,
    descricaoTipo: String,
    ementaDetalhada: Option<String>,
    keywords: String,
    uriPropPrincipal: Option<String>,
    uriPropAnterior: Option<String>,
    uriPropPosterior: Option<String>,
    urlInteiroTeor: Option<String>,
    urnFinal: Option<String>,
    texto: Option<String>,
    justificativa: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct Proposicao {
    id: u32,
    uri: String,
    siglaTipo: String,
    codTipo: u32,
    numero: u32,
    ano: u32,
    ementa: String,
    dataApresentacao: String,
}

impl std::fmt::Display for Proposicao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Write the desired output directly to the Formatter 'f'
        write!(
            f,
            "Proposição: {} {}/{}\nEmenta: {}\nData de Apresentação: {}",
            self.siglaTipo, self.numero, self.ano, self.ementa, self.dataApresentacao
        )
    }
}

impl std::fmt::Display for ProposicaoById {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Write the desired output directly to the Formatter 'f'
        write!(
            f,
            "Proposição: {} {}/{}\nEmenta: {}\nData de Apresentação: {}",
            self.siglaTipo, self.numero, self.ano, self.ementa, self.dataApresentacao
        )
    }
}

pub async fn get_proposicoes() -> Result<ResponseArray<Proposicao>, Error> {
    let url = format!("{}/{}", CD_URL, "proposicoes");
    let resp = reqwest::get(url).await?;
    let proposicoes: ResponseArray<Proposicao> = resp.json::<ResponseArray<Proposicao>>().await?;

    Ok(proposicoes)
}

pub async fn get_proposicao_by_id(id: u32) -> Result<ResponseObject<ProposicaoById>, Error> {
    let url = format!("{}/proposicoes/{}", CD_URL, id);
    let resp = reqwest::get(url).await?;
    let proposicao: ResponseObject<ProposicaoById> =
        resp.json::<ResponseObject<ProposicaoById>>().await?;
    Ok(proposicao)
}
