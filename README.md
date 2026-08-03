# MingTracker (MingT)

**MingTracker (MingT)** is an **OSINT (Open Source Intelligence)** automation library written in **Rust**, providing a simple and extensible API for **Lua/LuaJIT**.

Its goal is to offer a collection of modules that simplify information gathering, search automation, and OSINT workflows while combining Rust's performance and safety with Lua's simplicity and flexibility.

---

# Features

* Written in Rust
* Simple Lua/LuaJIT API
* High performance
* Modular architecture
* Easily extensible
* Designed for OSINT automation

---

# Project Structure

```text
mingt
├── dorks
└── ...
```

Each module provides functions focused on a specific OSINT capability.

Example:

```lua
mingt.dorks.search(...)
```

---

# Building

Compile the library:

```bash
cargo build --release
```

Cargo will generate:

```text
target/release/libmingt.so
```

---

# Using with LuaJIT

Configure LuaJIT to locate the shared library:

```bash
export LUA_CPATH="/path/to/library/?.so;;"
```

Example:

```bash
export LUA_CPATH="$(pwd)/target/release/?.so;;"
```

Load the module:

```lua
local mingt = require("libmingt")
```

---

# Dorks

The **Dorks** module performs search engine queries through the **SerpAPI**.

Currently supported search engines:

* Google
* Bing
* Yahoo
* DuckDuckGo

---

## Configuration

Set your SerpAPI key:

```bash
export SERPAPI_API_KEY="YOUR_API_KEY"
```

---

## Lua Example

```lua
local mingt = require("libmingt")

local results = mingt.dorks.search(
    os.getenv("SERPAPI_API_KEY"),
    'site:github.com ".env"',
    "google",
    {
        pages = 3,
        limit = 100
    }
)

for _, result in ipairs(results) do
    print(result.title)
    print(result.link)
end
```

---

## Command Line Example

If you're using the provided `dorks.lua` script:

```bash
export LUA_CPATH="$(pwd)/target/release/?.so;;"
export SERPAPI_API_KEY="YOUR_API_KEY"

luajit dorks.lua 'site:github.com ".env"'
```

Choose a different search engine:

```bash
luajit dorks.lua "site:github.com TOKEN" bing
```

Specify the number of pages and maximum results:

```bash
luajit dorks.lua "site:github.com password" google 5 200
```

Arguments:

```text
luajit dorks.lua "<query>" [engine] [pages] [limit]
```

---

# Example Output

```text
Result #1
Title: Example Repository
Link: https://github.com/example/project
Snippet: ...

------------------------------------------------------------------

Result #2
Title: Another Repository
Link: https://github.com/example/project2
Snippet: ...
```

---

# Purpose

MingTracker aims to simplify the development of OSINT automation tools using Lua while leveraging Rust for high-performance operations, API integrations, and data processing.

The library is organized into independent modules, allowing users to write concise Lua scripts for complex intelligence gathering tasks.

---
# Roadmap

## Completed

* ✅ Dorks

## Planned

* DNS
* WHOIS
* IP Intelligence
* ASN Lookup
* Email Intelligence
* Phone Intelligence
* GitHub
* GitLab
* Shodan
* Censys
* URLScan
* Archive.org
* SSL Certificate
* GeoIP
* Hashing
* Encoding
* Utilities
