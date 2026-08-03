use routes::deputados::*;
use routes::eventos::*;
use routes::orgaos::*;
use routes::partidos::*;
use routes::proposicoes::*;
mod routes;

// use std::collections::HashMap;

#[tokio::main]
async fn main() {
    // let _deputados = get_deputados().await.unwrap();
    // let _deputado = get_deputado_by_id(204379).await.unwrap();
    // let _proposicoes = get_proposicoes().await.unwrap();
    // let _proposicao = get_proposicao_by_id(119930).await.unwrap();
    // let _orgaos = get_orgaos().await.unwrap();
    // let _orgao = get_orgao_by_id(180).await.unwrap();
    // let _eventos = get_eventos().await.unwrap();
    // let _evento = get_evento_by_id(82678).await.unwrap();
    // let _partidos = get_partidos().await.unwrap();
    // let _partido = get_partido_by_id(37902).await.unwrap();
    let despesasbydep = get_despesas_by_deputado(204379).await.unwrap();
    // println!("{}", partido.dados);
    // println!("{}", orgao.dados);
    //println!("{}", evento.dados);
    // println!("{}", deputado.dados);
    // for deputado in &deputados.dados {
    //     println!("{}", deputado);
    // }
    // for org in &orgaos.dados {
    //     println!("{}\n", org);
    // }
    // for ev in &eventos.dados {
    //     println!("{}\n", ev);
    // }
    // for part in &partidos.dados {
    //     println!("{}\n", part);
    // }
    for desp in &despesasbydep.dados {
        println!("{}\n", desp);
    }
}
