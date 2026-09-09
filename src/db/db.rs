use rusqlite::{Connection, Result};

pub struct Db {
    _connection: Connection,
}

impl Db {
    pub fn new() -> Self {
        let conn = Connection::open_in_memory().expect("Failed to open in-memory db.");

        conn.execute(
            "CREATE TABLE IF NOT EXISTS gabinete(
            nome TEXT PRIMARY KEY,
            predio TEXT,
            sala TEXT,
            andar TEXT,
            telefone TEXT,
            email TEXT
        )",
            (),
        );

        conn.execute(
            "CREATE TABLE IF NOT EXISTS situacao_eleitoral(
            id INTEGER PRIMARY KEY,
            uri TEXT,
            nome TEXT,
            sigla_partido TEXT,
            uri_partido TEXT,
            sigla_uf TEXT,
            id_legislatura INTEGER,
            url_foto TEXT,
            email TEXT,
            data TEXT,
            nome_eleitoral TEXT,
            gabinete TEXT,
            situacao TEXT,
            condicao_eleitoral TEXT,
            descricao_status: TEXT
    ",
            (),
        );

        conn.execute(
            "CREATE TABLE IF NOT EXISTS deputado(
            id INTEGER PRIMARY KEY,
            uri TEXT,
            nome_civil TEXT,
            ultimo_status INTEGER,
            cpf INTEGER,
            sexo TEXT,
            url_website TEXT,
            rede_social TEXT,
            data_nascimento TEXT,
            data_falescimento TEXT,
            uf_nascimento TEXT,
            municipio_nascimento TEXT,
            escolaridade TEXT,
        )",
            (),
        );

        Self { _connection: conn }
    }
}
