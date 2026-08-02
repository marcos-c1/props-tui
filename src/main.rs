use routes::deputados::*;
mod routes;

// use std::collections::HashMap;

#[tokio::main]
async fn main() {
    let deputados = get_deputados().await.unwrap();
    let deputado = get_deputado_by_id(204379).await.unwrap();
    println!("{}", deputado.dados);
    // for deputado in &deputados.dados {
    //     println!("{}", deputado);
    // }
}
