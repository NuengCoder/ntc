//! ER-diagram generator for the `ndb` shell.
//!
//! `er` (aliases `gener` / `generate`) walks the open database's schema and
//! writes a self-contained HTML page: one card per table, columns with their
//! key/`NOT NULL` markers, and SVG connectors for every foreign key. No
//! external assets are referenced, so the generated page renders offline.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use super::db::Database;

/// One column shown inside an ER table card.
struct ErColumn {
    name: String,
    ty: String,
    pk: bool,
    not_null: bool,
}

/// One table (or view) card.
struct ErTable {
    name: String,
    kind: String,
    rows: usize,
    columns: Vec<ErColumn>,
}

/// One foreign-key link between two columns.
struct ErEdge {
    from_table: String,
    from_col: String,
    to_table: String,
    to_col: String,
}

/// Build the HTML and write it as `<file-stem>.er.html` inside `dir`.
/// Returns the path that was written.
pub fn write_er_diagram(db: &Database, dir: &Path) -> Result<PathBuf> {
    let html = generate_er_html(db)?;
    let stem = db
        .path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "database".to_string());
    let dest = dir.join(format!("{stem}.er.html"));
    std::fs::write(&dest, html).with_context(|| format!("failed to write {}", dest.display()))?;
    Ok(dest)
}

/// Render the whole ER page for `db`.
pub fn generate_er_html(db: &Database) -> Result<String> {
    render_page(db, false)
}

/// Render the ER diagram for embedding in `serve ndb`: the page keeps the
/// layout toolbar but drops its own title/meta header, because the host page
/// already shows which database is open.
pub fn generate_er_html_embedded(db: &Database) -> Result<String> {
    render_page(db, true)
}

fn render_page(db: &Database, embed: bool) -> Result<String> {
    let tables = collect_tables(db)?;
    let edges = collect_edges(db, &tables);
    Ok(render_html(db, &tables, &edges, embed))
}

/// Read every table/view together with its columns.
fn collect_tables(db: &Database) -> Result<Vec<ErTable>> {
    let mut out = Vec::new();
    for info in db.tables()? {
        let columns = db
            .columns(&info.name)
            .unwrap_or_default()
            .into_iter()
            .map(|c| ErColumn {
                name: c.name,
                ty: if c.col_type.is_empty() {
                    "ANY".to_string()
                } else {
                    c.col_type
                },
                pk: c.primary_key,
                not_null: c.not_null,
            })
            .collect();
        out.push(ErTable {
            name: info.name,
            kind: info.kind,
            rows: info.rows,
            columns,
        });
    }
    Ok(out)
}

/// Collect foreign-key edges, sorted so output is stable across runs.
/// `REFERENCES parent` without a column list leaves `to` empty; resolve it to
/// the parent's primary-key column so the connector can still be drawn.
fn collect_edges(db: &Database, tables: &[ErTable]) -> Vec<ErEdge> {
    let mut out = Vec::new();
    for table in tables {
        if table.kind == "view" {
            continue;
        }
        for fk in db.foreign_keys(&table.name).unwrap_or_default() {
            let to_col = if fk.to.is_empty() {
                tables
                    .iter()
                    .find(|t| t.name.eq_ignore_ascii_case(&fk.table))
                    .and_then(|t| t.columns.iter().find(|c| c.pk))
                    .map(|c| c.name.clone())
                    .unwrap_or_default()
            } else {
                fk.to
            };
            out.push(ErEdge {
                from_table: table.name.clone(),
                from_col: fk.from,
                to_table: fk.table,
                to_col,
            });
        }
    }
    out.sort_by(|a, b| {
        (
            a.from_table.to_lowercase(),
            a.from_col.to_lowercase(),
            a.to_table.to_lowercase(),
            a.to_col.to_lowercase(),
        )
            .cmp(&(
                b.from_table.to_lowercase(),
                b.from_col.to_lowercase(),
                b.to_table.to_lowercase(),
                b.to_col.to_lowercase(),
            ))
    });
    out
}

/// Escape text for safe interpolation into HTML text and attributes.
fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Serialize the foreign-key edges as a JS array literal. `<` is escaped so a
/// table/column name can never close the `<script>` element early.
fn edges_json(edges: &[ErEdge]) -> String {
    let rows: Vec<serde_json::Value> = edges
        .iter()
        .map(|e| {
            serde_json::json!({
                "fromTable": &e.from_table,
                "fromCol": &e.from_col,
                "toTable": &e.to_table,
                "toCol": &e.to_col,
            })
        })
        .collect();
    serde_json::Value::Array(rows)
        .to_string()
        .replace('<', "\\u003c")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

/// Build the final HTML document.
fn render_html(db: &Database, tables: &[ErTable], edges: &[ErEdge], embed: bool) -> String {
    let generated = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let title = format!("{} - ER diagram", db.name);
    let mut out = String::new();

    out.push_str("<!doctype html>\n<html lang=\"en\">\n<head>\n");
    out.push_str("<meta charset=\"utf-8\">\n");
    out.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    let _ = writeln!(out, "<title>{}</title>", esc(&title));
    out.push_str(CSS);
    out.push_str("</head>\n<body");
    if embed {
        out.push_str(" class=\"embed\"");
    }
    out.push_str(">\n");

    // Header. Embedded pages (the `serve ndb` iframe) skip the title block:
    // the host page already shows the database name.
    out.push_str("<header class=\"top\">\n");
    if !embed {
        let _ = writeln!(out, "<h1>{}</h1>", esc(&db.name));
        let _ = writeln!(
            out,
            "<p class=\"meta\">{} tables &middot; {} relationship(s) &middot; generated {}</p>",
            tables.len(),
            edges.len(),
            esc(&generated)
        );
    }
    out.push_str("<div class=\"toolbar\">");
    out.push_str("<button id=\"reset\" type=\"button\">Reset layout</button>");
    out.push_str("<span class=\"hint\">Drag a table by its header to rearrange &middot; hover to highlight its links</span>");
    out.push_str("</div>\n</header>\n");

    // Diagram: a free-form canvas of draggable cards with an SVG overlay.
    out.push_str("<main id=\"diagram\" class=\"diagram\">\n");
    out.push_str("<div id=\"canvas\" class=\"canvas\">\n");
    out.push_str("<svg id=\"edges\" aria-hidden=\"true\"><defs>");
    out.push_str("<marker id=\"arrow\" viewBox=\"0 0 10 10\" refX=\"9\" refY=\"5\" markerWidth=\"6\" markerHeight=\"6\" orient=\"auto-start-reverse\">");
    out.push_str("<path d=\"M 0 0 L 10 5 L 0 10 z\" fill=\"#38bdf8\"></path></marker></defs>");
    out.push_str("<g id=\"paths\"></g></svg>\n");
    render_cards(&mut out, tables);
    out.push_str("</div>\n</main>\n");

    // Text fallback so the relationships are readable without JS.
    out.push_str("<footer class=\"fallback\">\n<h2>Relationships</h2>\n");
    if edges.is_empty() {
        out.push_str("<p class=\"none\">No foreign keys found.</p>\n");
    } else {
        out.push_str("<ul class=\"rels\">\n");
        for e in edges {
            let _ = writeln!(
                out,
                "<li><code>{}.{}</code> &rarr; <code>{}.{}</code></li>",
                esc(&e.from_table),
                esc(&e.from_col),
                esc(&e.to_table),
                esc(&e.to_col)
            );
        }
        out.push_str("</ul>\n");
    }
    out.push_str("</footer>\n");

    // Inline data + drawing script (everything self-contained).
    let _ = writeln!(
        out,
        "<script>\nconst relations = {};\n{}",
        edges_json(edges),
        JS
    );
    out.push_str("</body>\n</html>\n");
    out
}

/// Render one card per table.
fn render_cards(out: &mut String, tables: &[ErTable]) {
    if tables.is_empty() {
        out.push_str("<p class=\"none\">This database has no tables.</p>\n");
        return;
    }
    for (ti, table) in tables.iter().enumerate() {
        let is_view = table.kind == "view";
        let _ = writeln!(
            out,
            "<section class=\"table\" id=\"t{}\" data-table=\"{}\">",
            ti,
            esc(&table.name)
        );
        let _ = writeln!(
            out,
            "<header class=\"thead\"><span class=\"tname\">{}</span><span class=\"badge {}\">{}</span></header>",
            esc(&table.name),
            if is_view { "badge-view" } else { "badge-table" },
            if is_view { "view" } else { "table" }
        );
        out.push_str("<table class=\"cols\"><tbody>");
        if table.columns.is_empty() {
            out.push_str("<tr class=\"col empty\"><td class=\"cname\">(no columns)</td></tr>");
        }
        for (ci, col) in table.columns.iter().enumerate() {
            let _ = write!(
                out,
                "<tr class=\"col\" id=\"t{}c{}\" data-col=\"{}\"><td class=\"cname\">",
                ti,
                ci,
                esc(&col.name)
            );
            if col.pk {
                out.push_str("<span class=\"key\">PK</span>");
            }
            let _ = write!(
                out,
                "{}</td><td class=\"ctype\">{}</td><td class=\"cflags\">{}</td></tr>",
                esc(&col.name),
                esc(&col.ty),
                if col.not_null { "NOT NULL" } else { "" }
            );
        }
        out.push_str("</tbody></table>");
        let _ = writeln!(
            out,
            "<footer class=\"tfoot\">{} row(s)</footer></section>",
            table.rows
        );
    }
}

const CSS: &str = r#"<style>
:root { color-scheme: dark; }
* { box-sizing: border-box; }
html, body { margin: 0; }
body {
  font-family: ui-sans-serif, system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  background: #0b1220;
  color: #e2e8f0;
}
.top { padding: 24px 32px 0; }
.top h1 { margin: 0; font-size: 26px; letter-spacing: .2px; word-break: break-word; }
.meta { margin: 6px 0 0; color: #94a3b8; font-size: 13px; }
.embed .top { padding: 14px 20px 0; }
.embed .canvas { margin: 0 20px; }
.embed .fallback { padding: 0 20px 32px; }
.toolbar { display: flex; align-items: center; flex-wrap: wrap; gap: 12px; margin-top: 12px; }
.toolbar button {
  font: inherit; font-size: 12px; color: #cbd5e1; background: #16263f;
  border: 1px solid #27405f; border-radius: 7px; padding: 6px 12px; cursor: pointer;
}
.toolbar button:hover { background: #1d3350; color: #e2e8f0; }
.toolbar .hint { color: #64748b; font-size: 12px; }
.diagram { position: relative; padding: 18px 0 48px; }
.canvas {
  position: relative;
  margin: 0 32px;
  min-width: 320px;
  min-height: 200px;
  padding: 10px;
  border: 1px dashed #1a2c46;
  border-radius: 12px;
  background-image: radial-gradient(circle, #162641 1px, transparent 1px);
  background-size: 24px 24px;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(270px, 1fr));
  gap: 22px;
  align-items: start;
}
.canvas.js { display: block; padding: 0; }
#edges { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; overflow: visible; z-index: 0; }
#paths path { stroke-linecap: round; transition: stroke-opacity .12s, stroke-width .12s; }
#paths.dim path:not(.active) { stroke-opacity: .07; }
#paths path.active { stroke: #7dd3fc; stroke-opacity: 1; stroke-width: 2.6; }
.table {
  position: relative;
  width: auto;
  background: #111c30;
  border: 1px solid #1f3352;
  border-radius: 10px;
  overflow: hidden;
  box-shadow: 0 8px 24px rgba(2, 8, 20, .45);
  z-index: 1;
  transition: box-shadow .12s, border-color .12s;
}
.canvas.js .table { position: absolute; width: 270px; }
.table:hover { border-color: #2b4a70; box-shadow: 0 10px 30px rgba(2, 8, 20, .6); }
.table.related { border-color: #2563eb; }
.table.dragging { z-index: 5; box-shadow: 0 18px 42px rgba(2, 8, 20, .75); }
.thead {
  display: flex; align-items: center; justify-content: space-between; gap: 8px;
  padding: 10px 14px;
  background: linear-gradient(180deg, #16263f, #101b2c);
  border-bottom: 1px solid #1f3352;
  cursor: grab;
  user-select: none;
  touch-action: none;
}
.table.dragging .thead { cursor: grabbing; }
.tname { font-weight: 700; font-size: 15px; color: #38bdf8; word-break: break-word; }
.badge { font-size: 10px; text-transform: uppercase; letter-spacing: .08em; padding: 2px 6px; border-radius: 999px; flex: none; }
.badge-table { background: #0e2a3f; color: #7dd3fc; border: 1px solid #164e63; }
.badge-view { background: #3b1f3a; color: #f0abfc; border: 1px solid #6b21a8; }
.cols { width: 100%; border-collapse: collapse; }
.col td { padding: 6px 14px; font-size: 13px; border-top: 1px solid #14233a; vertical-align: top; }
.col:first-child td { border-top: 0; }
.cname { color: #e2e8f0; white-space: nowrap; }
.ctype { color: #94a3b8; font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-size: 12px; white-space: nowrap; }
.cflags { color: #64748b; font-size: 11px; text-align: right; white-space: nowrap; }
.key { display: inline-block; margin-right: 6px; padding: 0 5px; border-radius: 4px; background: #3f2d00; color: #fbbf24; font-size: 10px; font-weight: 700; }
.tfoot { padding: 6px 14px; border-top: 1px solid #14233a; color: #64748b; font-size: 11px; }
.empty .cname { color: #64748b; font-style: italic; }
.fallback { padding: 0 32px 40px; color: #b6c2d4; }
.fallback h2 { font-size: 15px; color: #cbd5e1; margin: 8px 0; }
.rels { margin: 0; padding-left: 18px; font-size: 13px; }
.rels code { color: #7dd3fc; }
.none { color: #64748b; font-size: 13px; }
</style>
"#;

const JS: &str = r#"(function () {
  var diagram = document.getElementById('diagram');
  var canvas = document.getElementById('canvas');
  var svg = document.getElementById('edges');
  var layer = document.getElementById('paths');
  if (!diagram || !canvas || !svg || !layer) return;

  var NS = 'http://www.w3.org/2000/svg';
  var CARD_W = 270, GAP_X = 60, GAP_Y = 40, PAD = 8, MAX_COLS = 3;
  var cards = Array.prototype.slice.call(canvas.querySelectorAll('.table'));
  var map = new Map();

  cards.forEach(function (card) {
    var table = card.dataset.table;
    card.querySelectorAll('tr.col').forEach(function (row) {
      if (row.dataset.col === undefined) return;
      map.set(table + '\u0000' + row.dataset.col, row);
    });
  });

  // From here on the canvas is free-form; without JS the CSS grid stays usable.
  canvas.classList.add('js');

  function columnCount() {
    var available = Math.max(320, diagram.clientWidth - 64);
    var n = Math.floor((available + GAP_X) / (CARD_W + GAP_X));
    return Math.max(1, Math.min(MAX_COLS, n));
  }

  // Masonry placement: each card goes into the currently shortest column.
  function placement() {
    var cols = columnCount();
    var heights = [];
    for (var c = 0; c < cols; c++) heights.push(PAD);
    cards.forEach(function (card) {
      var col = 0;
      for (var i = 1; i < cols; i++) {
        if (heights[i] < heights[col]) col = i;
      }
      card.style.zIndex = '';
      card.style.left = (PAD + col * (CARD_W + GAP_X)) + 'px';
      card.style.top = heights[col] + 'px';
      heights[col] += card.offsetHeight + GAP_Y;
    });
    grow();
  }

  // Keep the canvas large enough for every card after a drag.
  function grow() {
    var maxX = 0, maxY = 0;
    cards.forEach(function (card) {
      maxX = Math.max(maxX, card.offsetLeft + card.offsetWidth);
      maxY = Math.max(maxY, card.offsetTop + card.offsetHeight);
    });
    var width = Math.max(diagram.clientWidth - 64, maxX + PAD);
    canvas.style.width = width + 'px';
    canvas.style.height = Math.max(200, maxY + PAD) + 'px';
  }

  var frame = 0;
  function scheduleDraw() {
    if (frame) return;
    frame = requestAnimationFrame(function () {
      frame = 0;
      draw();
    });
  }

  function draw() {
    while (layer.firstChild) layer.removeChild(layer.firstChild);
    var base = canvas.getBoundingClientRect();
    relations.forEach(function (rel) {
      var src = map.get(rel.fromTable + '\u0000' + rel.fromCol);
      var dst = map.get(rel.toTable + '\u0000' + rel.toCol);
      if (!src || !dst) return;
      var a = src.getBoundingClientRect();
      var b = dst.getBoundingClientRect();
      var ac = src.closest('.table').getBoundingClientRect();
      var bc = dst.closest('.table').getBoundingClientRect();
      var overlap = Math.min(ac.right, bc.right) - Math.max(ac.left, bc.left);
      var d;
      if (overlap > 20 && bc.top >= ac.bottom) {
        // Target sits below: link the source card's bottom to the target's top.
        var sx = a.left + a.width / 2 - base.left;
        var sy = ac.bottom - base.top;
        var tx = b.left + b.width / 2 - base.left;
        var ty = bc.top - base.top;
        var vy = Math.max(40, (ty - sy) * 0.5);
        d = 'M ' + sx + ' ' + sy + ' C ' + sx + ' ' + (sy + vy) + ', ' + tx + ' ' + (ty - vy) + ', ' + tx + ' ' + ty;
      } else if (overlap > 20 && ac.top >= bc.bottom) {
        // Target sits above: link the source card's top to the target's bottom.
        var ux = a.left + a.width / 2 - base.left;
        var uy = ac.top - base.top;
        var vx = b.left + b.width / 2 - base.left;
        var wy = bc.bottom - base.top;
        var vy2 = Math.max(40, (uy - wy) * 0.5);
        d = 'M ' + ux + ' ' + uy + ' C ' + ux + ' ' + (uy - vy2) + ', ' + vx + ' ' + (wy + vy2) + ', ' + vx + ' ' + wy;
      } else {
        var rightward = b.left >= a.right;
        var x1 = (rightward ? a.right : a.left) - base.left;
        var x2 = (rightward ? b.left : b.right) - base.left;
        var y1 = a.top + a.height / 2 - base.top;
        var y2 = b.top + b.height / 2 - base.top;
        var dx = Math.max(48, Math.abs(x2 - x1) * 0.5);
        var c1 = x1 + (rightward ? dx : -dx);
        var c2 = x2 + (rightward ? -dx : dx);
        d = 'M ' + x1 + ' ' + y1 + ' C ' + c1 + ' ' + y1 + ', ' + c2 + ' ' + y2 + ', ' + x2 + ' ' + y2;
      }
      var path = document.createElementNS(NS, 'path');
      path.setAttribute('d', d);
      path.setAttribute('fill', 'none');
      path.setAttribute('stroke', '#38bdf8');
      path.setAttribute('stroke-width', '1.8');
      path.setAttribute('stroke-opacity', '0.75');
      path.setAttribute('marker-end', 'url(#arrow)');
      path.setAttribute('data-from', rel.fromTable);
      path.setAttribute('data-to', rel.toTable);
      layer.appendChild(path);
    });
  }

  function focusTable(name) {
    var linked = {};
    linked[name] = true;
    var any = false;
    Array.prototype.forEach.call(layer.children, function (path) {
      var on = path.getAttribute('data-from') === name || path.getAttribute('data-to') === name;
      path.classList.toggle('active', on);
      if (on) {
        any = true;
        linked[path.getAttribute('data-from')] = true;
        linked[path.getAttribute('data-to')] = true;
      }
    });
    layer.classList.toggle('dim', any);
    cards.forEach(function (card) {
      card.classList.toggle('related', !!linked[card.dataset.table]);
    });
  }

  function clearFocus() {
    Array.prototype.forEach.call(layer.children, function (path) {
      path.classList.remove('active');
    });
    layer.classList.remove('dim');
    cards.forEach(function (card) { card.classList.remove('related'); });
  }

  var drag = null;
  var topZ = 1;

  function onMove(e) {
    if (!drag || e.pointerId !== drag.id) return;
    e.preventDefault();
    var base = canvas.getBoundingClientRect();
    var x = Math.max(0, e.clientX - base.left - drag.dx);
    var y = Math.max(0, e.clientY - base.top - drag.dy);
    drag.card.style.left = x + 'px';
    drag.card.style.top = y + 'px';
    grow();
    scheduleDraw();
  }

  function onEnd(e) {
    if (!drag || e.pointerId !== drag.id) return;
    drag.card.classList.remove('dragging');
    // Keep the last-dragged card above its neighbours so it never disappears.
    drag.card.style.zIndex = String(++topZ);
    drag = null;
    scheduleDraw();
  }

  cards.forEach(function (card) {
    var handle = card.querySelector('.thead');
    if (!handle) return;
    handle.addEventListener('pointerdown', function (e) {
      if (e.pointerType === 'mouse' && e.button !== 0) return;
      e.preventDefault();
      clearFocus();
      var rect = card.getBoundingClientRect();
      drag = {
        card: card,
        id: e.pointerId,
        dx: e.clientX - rect.left,
        dy: e.clientY - rect.top
      };
      card.classList.add('dragging');
      try { handle.setPointerCapture(e.pointerId); } catch (err) {}
    });
    card.addEventListener('mouseenter', function () { focusTable(card.dataset.table); });
    card.addEventListener('mouseleave', clearFocus);
  });

  window.addEventListener('pointermove', onMove, { passive: false });
  window.addEventListener('pointerup', onEnd);
  window.addEventListener('pointercancel', onEnd);

  var reset = document.getElementById('reset');
  if (reset) {
    reset.addEventListener('click', function () {
      placement();
      scheduleDraw();
    });
  }

  placement();
  draw();
  window.addEventListener('resize', function () { grow(); scheduleDraw(); });
  if (document.fonts && document.fonts.ready) { document.fonts.ready.then(scheduleDraw); }
})();
</script>
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    fn sample_db(dir: &Path) -> PathBuf {
        let path = dir.join("app.db");
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(
            "CREATE TABLE authors (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
             CREATE TABLE books (
               id INTEGER PRIMARY KEY,
               author_id INTEGER NOT NULL REFERENCES authors (id),
               title TEXT
             );
             CREATE VIEW titles AS SELECT title FROM books;",
        )
        .unwrap();
        path
    }

    #[test]
    fn html_contains_tables_columns_and_edges() {
        let tmp = tempfile::tempdir().unwrap();
        let path = sample_db(tmp.path());
        let db = Database::open(&path).unwrap();
        let html = generate_er_html(&db).unwrap();

        assert!(html.starts_with("<!doctype html>"));
        assert!(html.contains("<title>app.db - ER diagram</title>"));
        assert!(html.contains("id=\"canvas\""));
        assert!(html.contains("id=\"reset\""));
        assert!(html.contains("pointerdown"));
        assert!(html.contains("data-table=\"authors\""));
        assert!(html.contains("data-table=\"books\""));
        assert!(html.contains("data-table=\"titles\""));
        assert!(html.contains("data-col=\"author_id\""));
        assert!(html.contains("data-col=\"title\""));
        // The FK edge is serialized for the SVG layer and listed in the
        // no-JS fallback.
        assert!(html.contains("\"fromTable\":\"books\""));
        assert!(html.contains("\"toTable\":\"authors\""));
        assert!(html.contains("<code>books.author_id</code>"));
    }

    #[test]
    fn embedded_page_drops_only_the_title_block() {
        let tmp = tempfile::tempdir().unwrap();
        let path = sample_db(tmp.path());
        let db = Database::open(&path).unwrap();
        let embedded = generate_er_html_embedded(&db).unwrap();

        assert!(embedded.starts_with("<!doctype html>"));
        assert!(embedded.contains("<body class=\"embed\">"));
        assert!(!embedded.contains("<h1>"));
        assert!(!embedded.contains("generated "));
        // The diagram itself and its controls are still there.
        assert!(embedded.contains("id=\"canvas\""));
        assert!(embedded.contains("id=\"reset\""));
        assert!(embedded.contains("data-table=\"authors\""));
    }

    #[test]
    fn hostile_names_are_escaped() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("x.db");
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch("CREATE TABLE \"a<b>&\" (\"c<d>\" TEXT)")
            .unwrap();
        drop(conn);
        let db = Database::open(&path).unwrap();
        let html = generate_er_html(&db).unwrap();

        assert!(html.contains("a&lt;b&gt;&amp;"));
        assert!(html.contains("c&lt;d&gt;"));
        assert!(!html.contains("<b>&"));
        // A `</script>` in a name must never close the data script.
        assert!(!html.contains("</script><"));
    }

    #[test]
    fn script_breakout_is_escaped() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("y.db");
        let conn = Connection::open(&path).unwrap();
        // A foreign-key column carries the hostile name into the inline JSON.
        conn.execute_batch(
            "CREATE TABLE \"dst\" (\"id\" INTEGER PRIMARY KEY);
             CREATE TABLE \"src\" (\"</script>\" INTEGER REFERENCES \"dst\" (\"id\"));",
        )
        .unwrap();
        drop(conn);
        let db = Database::open(&path).unwrap();
        let html = generate_er_html(&db).unwrap();
        assert!(!html.contains("\"</script>\""));
        assert!(html.contains("\\u003c/script>"));
    }

    #[test]
    fn implicit_primary_key_targets_are_resolved() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("implicit.db");
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(
            "CREATE TABLE authors (id INTEGER PRIMARY KEY, name TEXT);
             CREATE TABLE books (id INTEGER PRIMARY KEY, author_id INTEGER REFERENCES authors);",
        )
        .unwrap();
        drop(conn);
        let db = Database::open(&path).unwrap();
        let html = generate_er_html(&db).unwrap();
        assert!(html.contains("\"toCol\":\"id\""));
        assert!(html.contains("<code>books.author_id</code> &rarr; <code>authors.id</code>"));
    }

    #[test]
    fn write_er_diagram_uses_db_stem() {
        let tmp = tempfile::tempdir().unwrap();
        let path = sample_db(tmp.path());
        let db = Database::open(&path).unwrap();
        let out = write_er_diagram(&db, tmp.path()).unwrap();

        assert_eq!(out.file_name().unwrap().to_string_lossy(), "app.er.html");
        assert!(out.exists());
        let html = std::fs::read_to_string(out).unwrap();
        assert!(html.contains("<!doctype html>"));
        assert!(html.contains("authors"));
    }
}
