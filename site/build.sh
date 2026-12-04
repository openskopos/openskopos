#!/bin/sh
# Builds openskopos.org into a folder (default: _site). Run it from the root
# of the repository. It needs pandoc 3.11 or later, and Node 20 or later for
# the tools at /tools/.
#
# Besides the HTML pages, it writes a Markdown copy of each page, sitemap.xml,
# llms.txt and llms-full.txt. The copy of /guide/ is /guide.md, and the same
# file is also at /guide/index.md, the URL that the site used before. The copy
# of the home page is /index.md. site/robots.txt allows every crawler. The
# sitemap lists only the HTML pages. The edge script (site/edge) marks each
# copy noindex, with the HTML page as its canonical URL, and answers
# Accept: text/markdown on a page URL with the copy.
#
# The schema files are not part of this build. The Deploy site workflow adds
# each tagged schema file to the folder.
set -eu

out="${1:-_site}"
rm -rf "$out"
mkdir -p "$out"

# The static files. The pandoc folder, this script, the tools source and the
# edge script (site/edge, which runs on the CDN) are not part of the site.
cp -R site/. "$out/"
rm -rf "$out/pandoc" "$out/build.sh" "$out/tools" "$out/edge"

# The tools at /tools/ are a Vite app in site/tools. It runs the WebAssembly
# build of skopos-core from the @openskopos/core package.
abs_out=$(cd "$out" && pwd)
(
  cd site/tools
  [ -d node_modules ] || npm ci --no-audit --no-fund
  npx tsc --noEmit
  npx vite build --logLevel warn --outDir "$abs_out/tools" --emptyOutDir
)
echo "site/tools -> /tools/"

# The agent skill, for download at /skills/openskopos/ (SKILL.md plus
# references/*.md) and as a single archive at /skills/openskopos.tar.gz.
# It lives in the plugin folder (plugins/openskopos). The page /docs/skill/
# shows SKILL.md and links to the reference guides.
mkdir -p "$out/skills"
cp -R plugins/openskopos/skills/openskopos "$out/skills/openskopos"
tar -czf "$out/skills/openskopos.tar.gz" -C plugins/openskopos/skills openskopos

# The diagrams of the documentation. The HTML pages inline them; the Markdown
# copies link to them here.
mkdir -p "$out/docs"
cp -R docs/images "$out/docs/images"

# The image for links on social sites.
cp brand/avatar-512-light.png "$out/og.png"

# The icons of the MCP server's entry in the MCP Registry (mcp/server.json).
# The registry entry also names /favicon.svg.
cp brand/avatar-512-light.png "$out/icon-light.png"
cp brand/avatar-512-dark.png "$out/icon-dark.png"

# The OpenSkopos Guide chapters, in reading order. Each line:
# source|folder|short sidebar label|page title|description
guide_chapters='
docs/guide/README.md|guide|Overview|The OpenSkopos Guide|Step-by-step guide to OpenSkopos: why it exists, installing skopos, editing in Markdown, tracking history, merging, compaction, agents, and libraries.
docs/guide/01-why-openskopos.md|guide/why-openskopos|1. Why OpenSkopos exists|1. Why OpenSkopos exists · Guide|Why team decisions drift out of sync in plain docs, and how stable item IDs help teams and AI coding agents.
docs/guide/02-install-and-first-document.md|guide/install-and-first-document|2. Install and first document|2. Install and first document · Guide|Install the skopos CLI, write a first intent document, assign IDs, and validate with check and fmt.
docs/guide/03-editing-in-markdown.md|guide/editing-in-markdown|3. Editing in Markdown|3. Editing in Markdown · Guide|Convert OpenSkopos documents to Markdown, edit by hand with generous reading, and save new versions with import.
docs/guide/04-how-items-connect.md|guide/how-items-connect|4. How items connect|4. How items connect · Guide|The twelve OpenSkopos item types, linking items with refs and supersedes, and citing reference strings in commits and tickets.
docs/guide/05-tracking-history.md|guide/tracking-history|5. Tracking history|5. Tracking history · Guide|Compare versions with diff, inspect full timelines with history, and trace why a decision changed with trace.
docs/guide/06-working-in-parallel.md|guide/working-in-parallel|6. Working in parallel|6. Working in parallel · Guide|Merge parallel specs with skopos merge, resolve conflicts with conflicts and resolve, and share vocabulary in a glossary.
docs/guide/07-keeping-an-area-clean.md|guide/keeping-an-area-clean|7. Keeping an area clean|7. Keeping an area clean · Guide|Compact accumulated versions and parallel documents into clean current drafts while keeping history traceable and archives searchable.
docs/guide/08-handing-off-to-agents.md|guide/handing-off-to-agents|8. Handing off to agents|8. Handing off to coding agents · Guide|Render specs for review, export to OpenSpec, Kiro, and Spec Kit, and connect coding agents with SKILL.md and the MCP server.
docs/guide/09-running-in-ci.md|guide/running-in-ci|9. Running skopos in CI|9. Running skopos in CI · Guide|Run skopos check, fmt, ids, and conflicts in GitHub Actions and pre-commit hooks to keep team specs valid.
docs/guide/10-using-the-libraries.md|guide/using-the-libraries|10. Using the libraries|10. Using the libraries · Guide|Use skopos-core in Rust and @openskopos/core in Node, TypeScript, and browsers.
'

# Each line: the Markdown file, the folder on the site, the page title,
# "toc" if the page gets a table of contents (the specification has its own),
# and the description for search engines (can be empty).
pages="
spec/0.3/README.md|spec/0.3|Specification 0.3||The OpenSkopos specification 0.3: the file format and rules for the decisions that a team makes before work is handed over to an AI agent.
spec/0.2/README.md|spec/0.2|Specification 0.2||The OpenSkopos specification 0.2: the file format for the decisions that a team makes before an AI agent builds the work.
spec/0.1/README.md|spec/0.1|Specification 0.1||The OpenSkopos specification 0.1: the file format for the decisions that a team makes before an AI agent builds the work.
RELEASES.md|changelog|Changelog||What each OpenSkopos release added, changed and removed: the format, the skopos command line tool, the Rust crates and the npm packages.
spec/CHANGELOG.md|spec/changelog|Changelog of the format||The changes to the OpenSkopos format, by format version.
docs/README.md|docs|Documentation||How to use OpenSkopos documents and the skopos tool for spec-driven development.
docs/install.md|docs/install|Install the skopos tool||Install the skopos command line tool on macOS, Linux or Windows, with Homebrew, an install script, Cargo or npm.
docs/mcp.md|docs/mcp|Use OpenSkopos from an agent|toc|Connect Claude Code, Codex, Cursor, VS Code or another AI agent to the free OpenSkopos MCP server to check, fix, convert and merge documents.
docs/editors.md|docs/editors|Editor support||Validation and completion for .skopos.json and .skopos.yaml files in VS Code and other editors.
docs/exporters.md|docs/exporters|Export to OpenSpec, Kiro and Spec Kit|toc|Export an OpenSkopos document to OpenSpec, Kiro or GitHub Spec Kit, and see where each item type goes in each tool.
docs/compaction.md|docs/compaction|Compaction|toc|Fold versions and parallel OpenSkopos documents into clean current drafts while keeping old decisions traceable and searchable.
docs/render.md|docs/render|Readable views of a document|toc|Show an OpenSkopos document as text in the terminal or as an HTML page, and style the HTML with CSS custom properties.
docs/skill.md|docs/skill|Agent skill||An agent skill that teaches Claude Code, Codex, Amp, Cursor and other AI coding agents to record decisions in the OpenSkopos format, and to check, version and merge them with the skopos tool.
docs/research/README.md|research|Research||Empirical benchmarks and studies on how teams keep decision history and how AI coding agents use it over time.
docs/research/long-horizon-agent-benchmark.md|research/long-horizon-agent-benchmark|Long-horizon agent benchmark|toc|Six-month, 19-ticket benchmark comparing OpenSkopos against living design docs and team threads with Claude Code.
crates/skopos/README.md|docs/cli|The skopos command line tool|toc|The skopos commands: check, fmt, convert, import, ids, export, diff, history, trace, merge, conflicts, resolve, compact and render.
crates/skopos-core/README.md|docs/rust|The skopos-core Rust library||Read, check, write, compare, merge and render OpenSkopos documents in Rust with the reference implementation.
npm/core/README.md|docs/javascript|The @openskopos/core npm package||Read, check, write, compare, merge and render OpenSkopos documents in Node and in browsers, with the reference implementation built to WebAssembly.
npm/cli/README.md|docs/npm-cli|The @openskopos/cli npm package||The skopos command line tool for Node on every platform, with the same commands and output as the native tool.
conformance/README.md|docs/conformance|Conformance cases||The documents that every OpenSkopos implementation must accept or reject, and the cases for Markdown, histories and merges.
docs/support.md|support|Support||How to get help with OpenSkopos, the skopos tool and the MCP server, and how to report a bug or a security problem.
docs/privacy.md|privacy|Privacy||Which data the openskopos.org website and the OpenSkopos MCP server handle, and why.
docs/terms.md|terms|Terms of use||The terms of use of the openskopos.org website and the free OpenSkopos MCP server.
$(echo "$guide_chapters" | while IFS='|' read -r gsrc gdir glabel gtitle gdesc; do
  [ -n "$gsrc" ] || continue
  printf '%s|%s|%s||%s\n' "$gsrc" "$gdir" "$gtitle" "$gdesc"
done)
"

# Renders the chapter sidebar HTML for one guide folder.
guide_nav_html() {
  cur="$1"
  printf '<ol>'
  echo "$guide_chapters" | while IFS='|' read -r _ gdir glabel _ _; do
    [ -n "$gdir" ] || continue
    if [ "$gdir" = "$cur" ]; then
      printf '<li><a href="/%s/" aria-current="page">%s</a></li>' "$gdir" "$glabel"
    else
      printf '<li><a href="/%s/">%s</a></li>' "$gdir" "$glabel"
    fi
  done
  printf '</ol>'
}

# Renders Previous / Next links for one guide folder.
guide_pager_html() {
  cur="$1"
  prev_dir="" prev_label="" found=0 next_dir="" next_label=""
  while IFS='|' read -r _ gdir glabel _ _; do
    [ -n "$gdir" ] || continue
    if [ "$found" = 1 ]; then
      next_dir="$gdir"
      next_label="$glabel"
      break
    fi
    if [ "$gdir" = "$cur" ]; then
      found=1
    else
      prev_dir="$gdir"
      prev_label="$glabel"
    fi
  done <<EOF
$guide_chapters
EOF
  if [ -n "$prev_dir" ]; then
    printf '<a class="pager-prev" href="/%s/"><span class="pager-dir">Previous</span><span class="pager-label">%s</span></a>' "$prev_dir" "$prev_label"
  fi
  if [ -n "$next_dir" ]; then
    printf '<a class="pager-next" href="/%s/"><span class="pager-dir">Next</span><span class="pager-label">%s</span></a>' "$next_dir" "$next_label"
  fi
}

# The x.y versions, newest first, from the headings of RELEASES.md, each with
# its latest full version for the download links, such as "0.2=0.2.0 0.1=0.1.0".
# The newest x.y uses the version of the packages. An older x.y uses its
# newest tag v<x.y>.<z>, or <x.y>.0 without tags (a shallow checkout). The
# install page gets them for its version picker (site/install.js).
package=$(sed -n 's/^version = "\(.*\)"$/\1/p' crates/skopos/Cargo.toml)
versions=$(
  for minor in $(sed -n 's/^## \([0-9][0-9]*\.[0-9][0-9]*\)$/\1/p' RELEASES.md); do
    case "$package" in
      "$minor".*) full=$package ;;
      *) full=$(git tag --list "v$minor.*" 2>/dev/null | sed 's/^v//' | sort -t. -k3,3n | tail -n 1) ;;
    esac
    printf '%s=%s ' "$minor" "${full:-$minor.0}"
  done | sed 's/ $//'
)

echo "$pages" | while IFS='|' read -r source folder title toc description; do
  [ -n "$source" ] || continue
  mkdir -p "$out/$folder"
  set -- "$source" --from gfm --to html5 --standalone \
    --template site/pandoc/template.html \
    --lua-filter site/pandoc/links.lua \
    --syntax-highlighting none --wrap none \
    --metadata pagetitle="$title" \
    --metadata source="$source" \
    --metadata folder="$folder" \
    --metadata description="$description" \
    --output "$out/$folder/index.html"
  # schema.org breadcrumbs: Home, then Documentation for the pages under
  # docs/, then the page.
  crumb() { printf '{"@type":"ListItem","position":%s,"name":"%s","item":"https://openskopos.org%s"}' "$1" "$2" "$3"; }
  case "$folder" in
    docs/*) crumbs="$(crumb 1 OpenSkopos /),$(crumb 2 Documentation /docs/),$(crumb 3 "$title" "/$folder/")" ;;
    guide/*) crumbs="$(crumb 1 OpenSkopos /),$(crumb 2 Guide /guide/),$(crumb 3 "$title" "/$folder/")" ;;
    research/*) crumbs="$(crumb 1 OpenSkopos /),$(crumb 2 Research /research/),$(crumb 3 "$title" "/$folder/")" ;;
    *) crumbs="$(crumb 1 OpenSkopos /),$(crumb 2 "$title" "/$folder/")" ;;
  esac
  set -- "$@" --variable breadcrumbs="{\"@context\":\"https://schema.org\",\"@type\":\"BreadcrumbList\",\"itemListElement\":[$crumbs]}"
  case "$folder" in
    guide|guide/*)
      set -- "$@" --metadata nav-guide=true
      set -- "$@" --variable guide-nav="$(guide_nav_html "$folder")"
      pager="$(guide_pager_html "$folder")"
      if [ -n "$pager" ]; then
        set -- "$@" --variable guide-pager="$pager"
      fi
      ;;
    spec/*)
      set -- "$@" --metadata nav-spec=true
      ;;
    research|research/*)
      set -- "$@" --metadata nav-research=true
      ;;
    docs/install)
      set -- "$@" --metadata nav-install=true
      set -- "$@" --metadata versions="$versions"
      ;;
    docs|docs/*|changelog)
      set -- "$@" --metadata nav-docs=true
      ;;
  esac
  # Add Copy buttons to code blocks on every page.
  set -- "$@" --metadata copy=true
  if [ "$toc" = toc ]; then
    set -- "$@" --toc --toc-depth 3
  fi
  pandoc "$@"
  # The same page as Markdown, for AI models and other tools, with the links
  # to the site as full URLs.
  pandoc "$source" --from gfm --to gfm --wrap none \
    --lua-filter site/pandoc/links.lua |
    sed "s|](/|](https://openskopos.org/|g" > "$out/$folder.md"
  cp "$out/$folder.md" "$out/$folder/index.md"
  echo "$source -> /$folder/"
done

site=https://openskopos.org

# The home page as Markdown. It is made from the HTML, without the images of
# the logo.
sed -n '/<main/,/<\/main>/p' site/index.html |
  pandoc --from html --to gfm-raw_html --wrap none |
  sed -e '1s|^# .*OpenSkopos$|# OpenSkopos|' -e "s|](/|](https://openskopos.org/|g" > "$out/index.md"
# The format version of the latest release, such as 0.2.
format=$(echo "$versions" | cut -d' ' -f1 | cut -d= -f1)

# The title and description of a page that is not made from Markdown.
html_title() { sed -n 's|.*<title>\(.*\)</title>.*|\1|p' "$1" | sed 's| · OpenSkopos$||'; }
html_description() { sed -n 's|.*<meta name="description" content="\([^"]*\)">.*|\1|p' "$1"; }

# sitemap.xml: every page of the site, with the date of the last commit that
# changed its source.
lastmod() { git log -1 --format=%cs -- "$@" 2>/dev/null || true; }
url() {
  printf '  <url><loc>%s%s</loc>' "$site" "$1"
  [ -z "$2" ] || printf '<lastmod>%s</lastmod>' "$2"
  printf '</url>\n'
}
{
  echo '<?xml version="1.0" encoding="UTF-8"?>'
  echo '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">'
  url / "$(lastmod site/index.html)"
  url /tools/ "$(lastmod site/tools)"
  for page in "$out"/tools/*/index.html; do
    url "/tools/$(basename "$(dirname "$page")")/" "$(lastmod site/tools)"
  done
  echo "$pages" | while IFS='|' read -r source folder title toc description; do
    [ -n "$source" ] || continue
    url "/$folder/" "$(lastmod "$source")"
  done
  url /skills/openskopos/SKILL.md "$(lastmod plugins/openskopos/skills/openskopos/SKILL.md)"
  for ref in plugins/openskopos/skills/openskopos/references/*.md; do
    url "/skills/openskopos/references/$(basename "$ref")" "$(lastmod "$ref")"
  done
  echo '</urlset>'
} > "$out/sitemap.xml"
echo "sitemap.xml: $(grep -c '<loc>' "$out/sitemap.xml") pages"

# llms.txt (https://llmstxt.org): a short guide to the site for AI models,
# with links to the Markdown copy of each page. llms-full.txt has the
# Markdown of the current specification and every documentation page in one
# file.
link() { printf -- '- [%s](%s)' "$1" "$2"; [ -z "${3:-}" ] || printf ': %s' "$3"; printf '\n'; }
# The pages whose folder matches one of the patterns.
pages_in() {
  echo "$pages" | while IFS='|' read -r source folder title toc description; do
    [ -n "$source" ] || continue
    for pattern in "$@"; do
      case "$folder" in $pattern)
        link "$title" "$site/$folder.md" "$description"
        break
        ;;
      esac
    done
  done
}
{
  echo "# OpenSkopos"
  echo
  echo "> OpenSkopos is an open, vendor-neutral file format and toolset for the decisions that a team makes before work is handed over to an AI agent. The format captures goals, requirements, constraints, assumptions, risks, open questions and decisions, each with a stable ID. The skopos command line tool and the skopos-core library check consistency, trace history, compact and search archives, render documents, and export them to OpenSpec, GitHub Spec Kit and Kiro."
  echo
  echo "The current version is $format. The tools read and write format $format. A document names its format version in \`\$schema\`, for example \`$site/schema/artifact/$format.json\`. Files end in \`.skopos.json\`, \`.skopos.yaml\` or \`.skopos.md\`. Everything is under the Apache License 2.0."
  echo
  echo "## Specification"
  echo
  pages_in "spec/$format"
  link "JSON Schema $format" "$site/schema/artifact/$format.json" "The JSON Schema of format $format."
  pages_in "spec/changelog"
  echo
  echo "## Documentation"
  echo
  pages_in guide "guide/*" research "research/*" docs "docs/*" changelog
  link "SKILL.md" "$site/skills/openskopos/SKILL.md" "The agent skill itself: how an AI coding agent records decisions in the OpenSkopos format and checks, versions and merges them with the skopos tool. Detailed guides live under $site/skills/openskopos/references/."
  echo
  echo "## Tools"
  echo
  for page in "$out"/tools/index.html "$out"/tools/*/index.html; do
    path=${page#"$out"}
    link "$(html_title "$page")" "$site${path%index.html}" "$(html_description "$page")"
  done
  echo
  echo "## Optional"
  echo
  link "All documentation in one file" "$site/llms-full.txt" "The specification $format and every documentation page as Markdown."
  echo "$pages" | while IFS='|' read -r source folder title toc description; do
    case "$folder" in spec/[0-9]*) [ "$folder" = "spec/$format" ] || link "$title" "$site/$folder.md" "An earlier format version." ;; esac
  done
  link "Source code" "https://github.com/openskopos/openskopos"
} > "$out/llms.txt"
{
  echo "# OpenSkopos"
  echo "$pages" | while IFS='|' read -r source folder title toc description; do
    [ -n "$source" ] || continue
    case "$folder" in spec/[0-9]*) [ "$folder" = "spec/$format" ] || continue ;; esac
    printf '\n\n<!-- %s/%s/ -->\n\n' "$site" "$folder"
    cat "$out/$folder.md"
  done
} > "$out/llms-full.txt"
echo "llms.txt, llms-full.txt: $(wc -c < "$out/llms-full.txt") bytes"

# Make sure that each link from the root of the site goes to a file of the
# site. The schema files are left out: the deploy adds them from their tags.
status=0
for link in $(grep -rhoE 'href="/[^"#]*' "$out" | sed 's/^href="//' | sort -u); do
  case "$link" in
    /schema/*) continue ;;
  esac
  if [ ! -e "$out$link" ] && [ ! -e "$out${link}index.html" ]; then
    echo "Broken link: $link" >&2
    status=1
  fi
done
exit $status
