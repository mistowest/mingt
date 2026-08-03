use mlua::{Lua, LuaSerdeExt, Result, Table, Value};
use reqwest::blocking::Client;
use serde_json::Value as JsonValue;
use std::{sync::OnceLock, time::Duration};

static CLIENT: OnceLock<Client> = OnceLock::new();

fn client() -> Result<&'static Client> {
    if let Some(client) = CLIENT.get() {
        return Ok(client);
    }

    let client = Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent("MingT/0.1")
        .build()
        .map_err(mlua::Error::external)?;

    let _ = CLIENT.set(client);

    CLIENT
        .get()
        .ok_or_else(|| mlua::Error::external("failed to initialize HTTP client"))
}

fn search(
    lua: &Lua,
    (api_key, query, engine, options): (
        String,
        String,
        String,
        Option<Table>,
    ),
) -> Result<Value> {
    let mut params = vec![
        ("api_key".to_string(), api_key),
        ("output".to_string(), "json".to_string()),
    ];

    match engine.as_str() {
        "google" => {
            params.push(("engine".into(), "google".into()));
            params.push(("q".into(), query));
            params.push(("google_domain".into(), get_option(&options, "google_domain", "google.com")?));
            params.push(("hl".into(), get_option(&options, "hl", "en")?));
            params.push(("gl".into(), get_option(&options, "gl", "us")?));
            params.push(("safe".into(), get_option(&options, "safe", "active")?));
        }

        "bing" => {
            params.push(("engine".into(), "bing".into()));
            params.push(("q".into(), query));
            params.push(("cc".into(), get_option(&options, "cc", "us")?));
            params.push(("mkt".into(), get_option(&options, "mkt", "en-US")?));
            params.push(("safeSearch".into(), get_option(&options, "safeSearch", "Moderate")?));
        }

        "yahoo" => {
            params.push(("engine".into(), "yahoo".into()));
            params.push(("p".into(), query));
            params.push(("yahoo_domain".into(), get_option(&options, "yahoo_domain", "search.yahoo.com")?));
            params.push(("vc".into(), get_option(&options, "vc", "us")?));
            params.push(("vl".into(), get_option(&options, "vl", "lang_en")?));
            params.push(("vm".into(), get_option(&options, "vm", "moderate")?));
        }

        "duckduckgo" => {
            params.push(("engine".into(), "duckduckgo_light".into()));
            params.push(("q".into(), query));
            params.push(("kl".into(), get_option(&options, "kl", "us-en")?));

            if let Some(df) = get_optional(&options, "df")? {
                params.push(("df".into(), df));
            }
        }

        _ => {
            return Err(mlua::Error::external(format!(
                "unsupported search engine: {engine}"
            )));
        }
    }

    let response = client()?
        .get("https://serpapi.com/search.json")
        .query(&params)
        .send()
        .map_err(mlua::Error::external)?
        .error_for_status()
        .map_err(mlua::Error::external)?;

    let json: JsonValue = response
        .json()
        .map_err(mlua::Error::external)?;

    let results = json
        .get("organic_results")
        .cloned()
        .unwrap_or(JsonValue::Array(Vec::new()));

    lua.to_value(&results)
}

fn get_option(
    table: &Option<Table>,
    key: &str,
    default: &str,
) -> Result<String> {
    Ok(get_optional(table, key)?
        .unwrap_or_else(|| default.to_string()))
}

fn get_optional(
    table: &Option<Table>,
    key: &str,
) -> Result<Option<String>> {
    match table {
        Some(t) => t.get(key),
        None => Ok(None),
    }
}

pub fn register(lua: &Lua, root: &Table) -> Result<()> {
    let dorks = lua.create_table()?;

    dorks.set(
        "search",
        lua.create_function(search)?,
    )?;

    root.set("dorks", dorks)?;

    Ok(())
}
