use routes::deputados::*;
use routes::eventos::*;
use routes::orgaos::*;
use routes::proposicoes::*;
mod routes;

// use std::collections::HashMap;

#[tokio::main]
async fn main() {
    let _deputados = get_deputados().await.unwrap();
    let _deputado = get_deputado_by_id(204379).await.unwrap();
    let _proposicoes = get_proposicoes().await.unwrap();
    let _proposicao = get_proposicao_by_id(119930).await.unwrap();
    let _orgaos = get_orgaos().await.unwrap();
    let _orgao = get_orgao_by_id(180).await.unwrap();
    let eventos = get_eventos().await.unwrap();
    // println!("{}", orgao.dados);
    // println!("{}", deputado.dados);
    // for deputado in &deputados.dados {
    //     println!("{}", deputado);
    // }
    // for org in &orgaos.dados {
    //     println!("{}\n", org);
    // }
    for ev in &eventos.dados {
        println!("{}\n", ev);
    }
}
