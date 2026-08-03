local mingt = require("libmingt")

local query = arg[1]
local engine = arg[2] or "google"
local pages = tonumber(arg[3]) or 3
local limit = tonumber(arg[4]) or 100

if not query or query == "" then
    io.stderr:write(
        'Usage: luajit dorks.lua "query" [engine] [pages] [limit]\n'
    )
    os.exit(1)
end

local api_key = os.getenv("SERPAPI_API_KEY")

if not api_key or api_key == "" then
    io.stderr:write("Error: SERPAPI_API_KEY is not defined\n")
    os.exit(1)
end

local options = {
    pages = pages,
    limit = limit,

    google_domain = "google.com",
    hl = "en",
    gl = "us",
    safe = "active",

    cc = "us",
    mkt = "en-US",
    safe_search = "Moderate",

    yahoo_domain = "search.yahoo.com",
    vc = "us",
    vl = "lang_en",
    vm = "moderate",

    kl = "us-en"
}

local ok, results = pcall(
    mingt.dorks.search,
    api_key,
    query,
    engine,
    options
)

if not ok then
    io.stderr:write("Search failed: " .. tostring(results) .. "\n")
    os.exit(1)
end

for index, result in ipairs(results) do
    print(("Result #%d"):format(index))
    print("Title:   " .. tostring(result.title or "N/A"))
    print("Link:    " .. tostring(result.link or "N/A"))

    if result.snippet then
        print("Snippet: " .. tostring(result.snippet))
    end

    print(string.rep("-", 70))
end

print(("Total results: %d"):format(#results))
