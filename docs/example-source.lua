-- For the pages under examples/ and example/: append, in tabs, the Markdown the
-- page is made from, and the LaTeX and the plain text that pandoc-xref makes of
-- it. HTML only; the PDF of the page is the LaTeX, typeset.

local function dirname(path)
  return path:match("^(.*[/\\])") or "./"
end

local function trimmed(text)
  return (text:gsub("%s+$", ""))
end

local function read(path)
  local f = assert(io.open(path, "r"))
  local text = f:read("a")
  f:close()
  return trimmed(text)
end

-- The document in another format, with the filter of this commit.
local function made(input, to)
  local root = dirname(input) .. "../../"
  local args = { "--quiet", "-F", root .. "target/release/pandoc-xref", "-N", "-t", to, input }
  if to == "latex" then
    args = { "-s", "--template", root .. "docs/source.latex", table.unpack(args) }
  end
  return trimmed(pandoc.pipe("pandoc", args, ""))
end

function Pandoc(doc)
  if not FORMAT:match("html") then return nil end
  local input = PANDOC_STATE.input_files[1]
  local tabs = pandoc.Blocks({})
  local function tab(title, class, text)
    tabs:insert(pandoc.Header(3, title, pandoc.Attr("", { "unnumbered" })))
    tabs:insert(pandoc.CodeBlock(text, pandoc.Attr("", { class })))
  end
  tab("Markdown", "markdown", read(input))
  tab("LaTeX", "latex", made(input, "latex"))
  tab("Plain text", "text", made(input, "plain"))

  doc.blocks:insert(pandoc.Header(2, "Source", pandoc.Attr("source", { "unnumbered" })))
  doc.blocks:insert(pandoc.Para({ pandoc.Str(
    "This page is made from the Markdown below. LaTeX gets commands, and does " ..
    "the numbering: the PDF of this page is that, typeset. Any other format, " ..
    "as the plain text here, gets the numbers.") }))
  doc.blocks:insert(pandoc.Div(tabs, pandoc.Attr("", { "panel-tabset" })))
  return doc
end
