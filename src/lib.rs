mod functions;

use mlua::{Lua, Result, Table};

#[mlua::lua_module(name = "libmingt")]
fn libmingt(lua: &Lua) -> Result<Table> {
    let module = lua.create_table()?;
    functions::dorks::register(lua, &module)?;

    Ok(module)
}
