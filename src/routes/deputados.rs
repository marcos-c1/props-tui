use crate::routes::padrao::*;
use reqwest::Error;
use serde::Deserialize;
use std::fmt;

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DespesasByDeputado {
    ano: u32,
    mes: u32,
    tipo_despesa: String,
    cod_documento: String,
    tipo_documento: String,
    cod_tipo_documento: u32,
    data_documento: String,
    num_documento: String,
    valor_documento: f64,
    url_documento: String,
    nome_fornecedor: String,
    cnpj_cpf_fornecedor: String,
    valor_liquido: f64,
    valor_glosa: f64,
    num_ressarcimento: Option<String>,
    cod_lote: u32,
    parcela: u32,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Gabinete {
    nome: String,
    predio: String,
    sala: String,
    andar: String,
    telefone: String,
    email: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SituacaoEleitoral {
    id: u32,
    uri: String,
    nome: String,
    sigla_partido: String,
    uri_partido: Option<String>,
    sigla_uf: String,
    id_legislatura: u32,
    url_foto: String,
    email: Option<String>,
    data: String,
    nome_eleitoral: String,
    gabinete: Gabinete,
    situacao: String,
    condicao_eleitoral: String,
    descricao_status: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DeputadoById {
    id: u32,
    uri: String,
    nome_civil: String,
    ultimo_status: SituacaoEleitoral,
    cpf: String,
    sexo: char,
    url_website: Option<String>,
    rede_social: Option<Vec<String>>,
    data_nascimento: String,
    data_falescimento: Option<String>,
    uf_nascimento: String,
    municipio_nascimento: String,
    escolaridade: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Deputado {
    id: u32,
    uri: String,
    nome: String,
    sigla_partido: String,
    uri_partido: Option<String>,
    sigla_uf: String,
    id_legislatura: u32,
    url_foto: String,
    email: Option<String>,
}

impl std::fmt::Display for Deputado {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Write the desired output directly to the Formatter 'f'
        write!(
            f,
            "Deputado: {} (Partido: {})",
            self.nome, self.sigla_partido
        )
    }
}

impl std::fmt::Display for DeputadoById {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Write the desired output directly to the Formatter 'f'
        write!(
            f,
            "Deputado: {} (Partido: {})",
            self.nome_civil, self.ultimo_status.sigla_partido
        )
    }
}

impl std::fmt::Display for DespesasByDeputado {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Write the desired output directly to the Formatter 'f'
        write!(
            f,
            "Despesa: {}\nTipo Documento: {}\nData: {}/{}\nValor: {}\nFornecedor: {}\nCPF ou CNPJ do Fornecedor: {}\nQtd. de parcelas: {}",
            self.tipo_despesa,
            self.tipo_documento,
            self.mes,
            self.ano,
            self.valor_liquido,
            self.nome_fornecedor,
            self.cnpj_cpf_fornecedor,
            self.parcela
        )
    }
}

pub async fn get_deputados() -> Result<ResponseArray<Deputado>, Error> {
    let url = format!("{}/{}", CD_URL, "deputados");
    let resp = reqwest::get(url).await?;
    let deputados: ResponseArray<Deputado> = resp.json::<ResponseArray<Deputado>>().await?;

    Ok(deputados)
}

pub async fn get_deputado_by_id(id: u32) -> Result<ResponseObject<DeputadoById>, Error> {
    let url = format!("{}/deputados/{}", CD_URL, id);
    let resp = reqwest::get(url).await?;
    let deputado: ResponseObject<DeputadoById> =
        resp.json::<ResponseObject<DeputadoById>>().await?;
    Ok(deputado)
}

pub async fn get_despesas_by_deputado(
    id_deputado: u32,
) -> Result<ResponseArray<DespesasByDeputado>, Error> {
    let url = format!("{}/deputados/{}/despesas", CD_URL, id_deputado);
    let resp = reqwest::get(url).await?;
    let despesas: ResponseArray<DespesasByDeputado> =
        resp.json::<ResponseArray<DespesasByDeputado>>().await?;
    Ok(despesas)
}

#[tokio::test]
async fn test_deputado() {
    let deputado = get_deputado_by_id(204379).await.unwrap();
    assert_eq!(deputado.dados.nome_civil, "ACÁCIO DA SILVA FAVACHO NETO");
}

#[tokio::test]
async fn test_despesas_by_deputado() {
    let deputado = get_despesas_by_deputado(204379).await.unwrap();
    assert!(deputado.dados.is_empty());
}

#[tokio::test]
async fn test_deputados() {
    let deputados = get_deputados().await.unwrap();
    assert!(deputados.dados.len() > 0);
}
