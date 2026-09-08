use crate::routes::padrao::*;
use reqwest::Error;
use serde::Deserialize;
use std::fmt;

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct StatusProposicao {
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
    url: Option<String>,
    ambito: String,
    apreciacao: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ProposicaoById {
    id: u32,
    uri: String,
    sigla_tipo: String,
    cod_tipo: u32,
    numero: u32,
    ano: u32,
    ementa: String,
    data_apresentacao: String,
    uri_orgao_numerador: String,
    status_proposicao: StatusProposicao,
    uri_autores: Option<String>,
    descricao_tipo: String,
    ementa_detalhada: Option<String>,
    keywords: String,
    uri_prop_principal: Option<String>,
    uri_prop_anterior: Option<String>,
    uri_prop_posterior: Option<String>,
    url_inteiro_teor: Option<String>,
    urn_final: Option<String>,
    texto: Option<String>,
    justificativa: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Proposicao {
    id: u32,
    uri: String,
    sigla_tipo: String,
    cod_tipo: u32,
    numero: u32,
    ano: u32,
    ementa: String,
    data_apresentacao: String,
}

impl std::fmt::Display for Proposicao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Write the desired output directly to the Formatter 'f'
        write!(
            f,
            "Proposição: {} {}/{}\nEmenta: {}\nData de Apresentação: {}",
            self.sigla_tipo, self.numero, self.ano, self.ementa, self.data_apresentacao
        )
    }
}

impl std::fmt::Display for ProposicaoById {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Write the desired output directly to the Formatter 'f'
        write!(
            f,
            "Proposição: {} {}/{}\nEmenta: {}\nData de Apresentação: {}",
            self.sigla_tipo, self.numero, self.ano, self.ementa, self.data_apresentacao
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

#[tokio::test]
async fn test_proposicao() {
    let proposicao = get_proposicao_by_id(119930).await.unwrap();
    assert_eq!(proposicao.dados.sigla_tipo, "PL");
    assert_eq!(proposicao.dados.cod_tipo, 139);
    assert_eq!(proposicao.dados.numero, 1257);
    assert_eq!(proposicao.dados.ano, 2003);
    assert_eq!(
        proposicao.dados.ementa,
        "Isenta pessoas reconhecidamente pobres do pagamento de custas e emolumentos para casamento civil."
    );
}

#[tokio::test]
async fn test_proposicoes() {
    let proposicoes = get_proposicoes().await.unwrap();
    assert!(proposicoes.dados.len() > 0);
}
