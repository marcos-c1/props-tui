use crate::routes::padrao::*;
use reqwest::Error;
use serde::Deserialize;
use std::fmt;

#[derive(Deserialize, Debug)]
pub struct DespesasByDeputado {
    ano: u32,
    mes: u32,
    tipoDespesa: String,
    codDocumento: String,
    tipoDocumento: String,
    codTipoDocumento: u32,
    dataDocumento: String,
    numDocumento: String,
    valorDocumento: f64,
    urlDocumento: String,
    nomeFornecedor: String,
    cnpjCpfFornecedor: String,
    valorLiquido: f64,
    valorGlosa: f64,
    numRessarcimento: Option<String>,
    codLote: u32,
    parcela: u32,
}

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

impl std::fmt::Display for DespesasByDeputado {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Write the desired output directly to the Formatter 'f'
        write!(
            f,
            "Despesa: {}\nTipo Documento: {}\nData: {}/{}\nValor: {}\nFornecedor: {}\nCPF ou CNPJ do Fornecedor: {}\nQtd. de parcelas: {}",
            self.tipoDespesa,
            self.tipoDocumento,
            self.mes,
            self.ano,
            self.valorLiquido,
            self.nomeFornecedor,
            self.cnpjCpfFornecedor,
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
