-- Pandoc filter for the site build. It changes the relative links in a
-- Markdown file of the repository:
--
-- * A link to a file that the site renders goes to the page on the site.
-- * A link to any other file goes to the file on GitHub.
--
-- So the same Markdown files work on GitHub and on the site.
--
-- In the changelog (RELEASES.md), it gives each version heading the stable
-- ID v<version>, such as v0.2.0, and each section under it an ID such as
-- v0.2.0-added.
--
-- It also marks the code in tables that must not break across lines (see
-- Table at the end of this file).

local pages = {
  ["spec/0.3/README.md"] = "/spec/0.3/",
  ["spec/0.2/README.md"] = "/spec/0.2/",
  ["spec/0.1/README.md"] = "/spec/0.1/",
  ["spec/CHANGELOG.md"] = "/spec/changelog/",
  ["RELEASES.md"] = "/changelog/",
  ["docs/README.md"] = "/docs/",
  ["docs/guide/README.md"] = "/guide/",
  ["docs/guide/01-why-openskopos.md"] = "/guide/why-openskopos/",
  ["docs/guide/02-install-and-first-document.md"] = "/guide/install-and-first-document/",
  ["docs/guide/03-editing-in-markdown.md"] = "/guide/editing-in-markdown/",
  ["docs/guide/04-how-items-connect.md"] = "/guide/how-items-connect/",
  ["docs/guide/05-tracking-history.md"] = "/guide/tracking-history/",
  ["docs/guide/06-working-in-parallel.md"] = "/guide/working-in-parallel/",
  ["docs/guide/07-keeping-an-area-clean.md"] = "/guide/keeping-an-area-clean/",
  ["docs/guide/08-handing-off-to-agents.md"] = "/guide/handing-off-to-agents/",
  ["docs/guide/09-running-in-ci.md"] = "/guide/running-in-ci/",
  ["docs/guide/10-using-the-libraries.md"] = "/guide/using-the-libraries/",
  ["docs/install.md"] = "/docs/install/",
  ["docs/mcp.md"] = "/docs/mcp/",
  ["docs/editors.md"] = "/docs/editors/",
  ["docs/exporters.md"] = "/docs/exporters/",
  ["docs/compaction.md"] = "/docs/compaction/",
  ["docs/render.md"] = "/docs/render/",
  ["docs/skill.md"] = "/docs/skill/",
  ["docs/research/README.md"] = "/research/",
  ["docs/research/long-horizon-agent-benchmark.md"] = "/research/long-horizon-agent-benchmark/",
  ["docs/support.md"] = "/support/",
  ["docs/privacy.md"] = "/privacy/",
  ["docs/terms.md"] = "/terms/",
  ["plugins/openskopos/skills/openskopos/SKILL.md"] = "/skills/openskopos/SKILL.md",
  ["plugins/openskopos/skills/openskopos/references/install.md"] = "/skills/openskopos/references/install.md",
  ["plugins/openskopos/skills/openskopos/references/authoring.md"] = "/skills/openskopos/references/authoring.md",
  ["plugins/openskopos/skills/openskopos/references/versions-and-merge.md"] = "/skills/openskopos/references/versions-and-merge.md",
  ["plugins/openskopos/skills/openskopos/references/integrations.md"] = "/skills/openskopos/references/integrations.md",
  ["plugins/openskopos/skills/openskopos"] = "/skills/openskopos.tar.gz",
  ["crates/skopos/README.md"] = "/docs/cli/",
  ["crates/skopos-core/README.md"] = "/docs/rust/",
  ["npm/core/README.md"] = "/docs/javascript/",
  ["npm/cli/README.md"] = "/docs/npm-cli/",
  ["conformance/README.md"] = "/docs/conformance/",
  ["schema/artifact/0.3.json"] = "/schema/artifact/0.3.json",
  ["schema/artifact/0.2.json"] = "/schema/artifact/0.2.json",
  ["schema/artifact/0.1.json"] = "/schema/artifact/0.1.json",
}

local github = "https://github.com/openskopos/openskopos/"
local source = PANDOC_STATE.input_files[1]

-- Joins the parts of a path and removes "." and "..".
local function normalize(path)
  local parts = {}
  for part in path:gmatch("[^/]+") do
    if part == ".." then
      table.remove(parts)
    elseif part ~= "." then
      table.insert(parts, part)
    end
  end
  return table.concat(parts, "/")
end

function Link(link)
  local target = link.target
  -- Keep links with a scheme (https:, mailto:), links in the same page and
  -- links from the root of the site.
  if target:match("^%a[%w+.-]*:") or target:match("^#") or target:match("^/") then
    return nil
  end
  local path, fragment = target:match("^([^#]*)(.*)$")
  local folder = source:match("^(.*)/") or ""
  local file = normalize(folder .. "/" .. path)
  if pages[file] then
    link.target = pages[file] .. fragment
  elseif path:match("/$") or file == "" then
    link.target = github .. "tree/main/" .. file .. fragment
  else
    link.target = github .. "blob/main/" .. file .. fragment
  end
  return link
end

-- A diagram is an SVG file in docs/images, alone in a paragraph:
-- ![description](images/name.svg). In the HTML page the SVG is inlined, so it
-- uses the fonts and colours of the page, also in dark mode. In the Markdown
-- copy it stays an image, with its address on the site.
function Para(para)
  local image = #para.content == 1 and para.content[1]
  if not image or image.t ~= "Image" or not image.src:match("%.svg$")
    or image.src:match("^%a[%w+.-]*:") or image.src:match("^/") then
    return nil
  end
  local folder = source:match("^(.*)/") or ""
  local file = normalize(folder .. "/" .. image.src)
  if FORMAT:match("html") then
    local f = assert(io.open(file))
    local svg = f:read("a")
    f:close()
    return pandoc.RawBlock("html", '<figure class="diagram">' .. svg .. "</figure>")
  end
  image.src = "/" .. file
  return para
end

-- In a table, code that is short or has no spaces, such as a field name or
-- command flag, must not break across lines (class "nowrap" in style.css).
function Table(tbl)
  return tbl:walk({
    Code = function(code)
      if not code.text:find("%s") or #code.text <= 24 then
        code.classes:insert("nowrap")
      end
      return code
    end,
  })
end

-- The page of the agent skill ends with the whole text of the skill, so
-- people can read and copy it on the site.
if source == "docs/skill.md" then
  function Pandoc(doc)
    local file = assert(io.open("plugins/openskopos/skills/openskopos/SKILL.md"))
    doc.blocks:insert(pandoc.CodeBlock(file:read("a"):gsub("\n$", ""), pandoc.Attr("", { "markdown" })))
    file:close()
    return doc
  end
end

-- The stable IDs of the changelog headings.
if source == "RELEASES.md" then
  local version = nil
  function Header(h)
    local text = pandoc.utils.stringify(h.content)
    if h.level == 2 then
      version = "v" .. text
      h.identifier = version
    elseif h.level == 3 and version then
      h.identifier = version .. "-" .. text:lower():gsub("%s+", "-")
    end
    return h
  end
end
