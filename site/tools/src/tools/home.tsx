import { tools, type Go } from "../nav";

export function Home({ go }: { go: Go }) {
  return (
    <div class="home-tools">
      <h1>Tools for OpenSkopos documents</h1>
      <p class="lead">
        Check, write and compare the documents that record what a team decided before work is handed over to an AI agent. The tools run the reference implementation in this page, so they give the same results as the{" "}
        <a href="/docs/cli/">skopos command line tool</a>. Your documents never leave your browser.
      </p>
      <div class="cta">
        <a class="btn" href="/tools/author/" onClick={(e) => { if (e.metaKey || e.ctrlKey || e.shiftKey) return; e.preventDefault(); go("author"); }}>
          Start a document
        </a>
        <a href="/tools/validate/" onClick={(e) => { if (e.metaKey || e.ctrlKey || e.shiftKey) return; e.preventDefault(); go("validate"); }}>
          or check a file you have
        </a>
      </div>
      <ul class="tool-cards">
        {tools.map((t) => (
          <li>
            <a
              href={`/tools/${t.id}/`}
              onClick={(e) => {
                if (e.metaKey || e.ctrlKey || e.shiftKey) return;
                e.preventDefault();
                go(t.id);
              }}
            >
              <span class="name">{t.label}</span>
              <span class="blurb">{t.blurb}</span>
            </a>
          </li>
        ))}
      </ul>
    </div>
  );
}
