mod render;
mod template;

use crate::error::NixDocError;
use crate::OptionDoc;
use comrak::Options as ComrakOptions;
use render::CATEGORIES;
use std::collections::{BTreeMap, HashSet};
use template::{HTML_TEMPLATE_HEAD, SEARCH_SCRIPT_TEMPLATE};

#[derive(Default)]
struct TreeNode {
    option_index: Option<usize>,
    children: BTreeMap<String, TreeNode>,
}

fn insert_tree_option(nodes: &mut BTreeMap<String, TreeNode>, segments: &[&str], index: usize) {
    let node = nodes.entry(segments[0].to_string()).or_default();
    if segments.len() == 1 {
        node.option_index = Some(index);
    } else {
        insert_tree_option(&mut node.children, &segments[1..], index);
    }
}

fn build_option_tree(options: &[OptionDoc]) -> BTreeMap<String, TreeNode> {
    let mut roots: BTreeMap<String, TreeNode> = BTreeMap::new();
    for (index, option) in options.iter().enumerate() {
        let segments: Vec<_> = option.name.split('.').collect();
        insert_tree_option(&mut roots, &segments, index);
    }
    roots
}

fn render_tree_nodes(nodes: &BTreeMap<String, TreeNode>, depth: usize) -> String {
    let mut html = String::from("<ul class=\"option-tree-list\">\n");
    for (segment, node) in nodes {
        html.push_str("    <li>\n");
        if node.children.is_empty() {
            if let Some(index) = node.option_index {
                html.push_str(&format!(
                    "        <button type=\"button\" class=\"tree-option\" data-option-index=\"{index}\">{}</button>\n",
                    html_escape::encode_text(segment)
                ));
            } else {
                html.push_str(&format!(
                    "        <span class=\"tree-label\">{}</span>\n",
                    html_escape::encode_text(segment)
                ));
            }
        } else {
            html.push_str("        <div class=\"tree-row\">\n");
            if let Some(index) = node.option_index {
                html.push_str(&format!(
                    "            <button type=\"button\" class=\"tree-option\" data-option-index=\"{index}\">{}</button>\n",
                    html_escape::encode_text(segment)
                ));
            } else {
                html.push_str(&format!(
                    "            <span class=\"tree-label\">{}</span>\n",
                    html_escape::encode_text(segment)
                ));
            }
            let expanded = depth == 0;
            html.push_str(&format!(
                "            <button type=\"button\" class=\"tree-expand\" aria-expanded=\"{expanded}\" aria-label=\"Toggle option group\">{}</button>\n",
                if expanded { "-" } else { "+" }
            ));
            html.push_str("        </div>\n");
            html.push_str(&format!(
                "        <div class=\"tree-children\"{}>\n",
                if expanded { "" } else { " hidden" }
            ));
            html.push_str(&render_tree_nodes(&node.children, depth + 1));
            html.push_str("        </div>\n");
        }
        html.push_str("    </li>\n");
    }
    html.push_str("</ul>\n");
    html
}

/// Generates an HTML document containing comprehensive documentation for NixOS module options.
///
/// # Arguments
/// - `options`: A slice of option documentation entries to render as HTML.
///
/// # Returns
/// A `Result` containing the complete HTML document with styling and navigation or an error.
pub fn generate_html(options: &[OptionDoc]) -> Result<String, NixDocError> {
    let mut output = String::with_capacity(options.len() * 800 + 1500);
    output.push_str(HTML_TEMPLATE_HEAD);

    // Set up markdown rendering options
    let mut comrak_options = ComrakOptions::default();
    comrak_options.extension.strikethrough = true;
    comrak_options.extension.table = true;
    comrak_options.extension.autolink = true;
    comrak_options.extension.tasklist = true;
    comrak_options.extension.alerts = true;
    comrak_options.render.r#unsafe = true; // Allow HTML in markdown (if needed)

    let mut categories_present = HashSet::new();

    // Per-option search text and category, parallel to the `.option`
    // elements below - handed to the search Worker, which has no DOM access.
    let mut search_index: Vec<String> = Vec::with_capacity(options.len());
    let mut category_index: Vec<&'static str> = Vec::with_capacity(options.len());
    let mut body = String::with_capacity(options.len() * 700);

    for option in options {
        search_index.push(render::search_index_entry(option));

        let (article, category) = render::render_option(option, &comrak_options);
        category_index.push(category.0);
        categories_present.insert(category);
        body.push_str(&article);
    }

    let tree = build_option_tree(options);
    let tree_html = if tree.is_empty() {
        "<p class=\"tree-empty\">No options available</p>".to_string()
    } else {
        render_tree_nodes(&tree, 0)
    };

    let mut legend = String::new();
    for (class, label) in CATEGORIES {
        if categories_present.contains(&(class, label)) {
            legend.push_str(&format!(
                r#"            <button type="button" class="legend-chip t-{class}" data-category="{class}">{label}</button>
"#
            ));
        }
    }

    output.push_str(&format!(
        r#"<div class="page-layout">
    <aside class="option-tree" id="option-tree" aria-label="Option navigation">
        <p class="tree-title">Browse options</p>
{tree_html}    </aside>
    <main class="page-content">
        <button type="button" class="tree-nav-toggle" id="tree-toggle" aria-controls="option-tree" aria-expanded="false">Browse options</button>
    <div class="masthead-top">
        <h1 class="eyebrow">Nix Options</h1>
        <div class="masthead-right">
            <p class="opt-count"><strong>{count}</strong> option{plural}</p>
            <button type="button" id="theme-toggle" class="theme-toggle" aria-label="Switch to dark theme">
                <svg class="icon-sun" viewBox="0 0 16 16" fill="none" aria-hidden="true">
                    <circle cx="8" cy="8" r="3" stroke="currentColor" stroke-width="1.3"/>
                    <path d="M8 1v2M8 13v2M1 8h2M13 8h2M3.5 3.5l1.4 1.4M11.1 11.1l1.4 1.4M3.5 12.5l1.4-1.4M11.1 4.9l1.4-1.4" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/>
                </svg>
                <svg class="icon-moon" viewBox="0 0 16 16" fill="none" aria-hidden="true">
                    <path d="M13.5 9.5A5.5 5.5 0 1 1 6.5 2.5a4.25 4.25 0 1 0 7 7Z" fill="currentColor"/>
                </svg>
            </button>
        </div>
    </div>
    <div class="toolbar">
        <div class="search-row">
            <svg class="search-icon" viewBox="0 0 16 16" fill="none" aria-hidden="true">
                <circle cx="7" cy="7" r="5.25" stroke="currentColor" stroke-width="1.5"/>
                <path d="M11 11L14.5 14.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
            </svg>
            <input type="text" id="search-input" placeholder="Search options" autocomplete="off" aria-label="Search options">
            <kbd class="search-kbd">/</kbd>
        </div>
        <div id="search-status" role="status"></div>
        <div class="legend" role="group" aria-label="Filter by type">
{legend}        </div>
    </div>
"#,
        count = options.len(),
        plural = if options.len() == 1 { "" } else { "s" },
        tree_html = tree_html,
    ));

    output.push_str(&body);

    output.push_str(&format!(
        r#"    <p class="footer">generated with <a href="{}">{}</a></p>
    </main>
</div>
"#,
        option_env!("CARGO_PKG_REPOSITORY").unwrap_or(env!("CARGO_PKG_NAME")),
        env!("CARGO_PKG_NAME")
    ));

    // Inject the instant search script with its per-option search index.
    // The `</` guard prevents a description or example containing that
    // literal text from prematurely closing the <script> tag.
    let search_index_json = serde_json::to_string(&search_index)
        .map_err(|e| NixDocError::Serialization(e.to_string()))?
        .replace("</", "<\\/");
    let category_index_json = serde_json::to_string(&category_index)
        .map_err(|e| NixDocError::Serialization(e.to_string()))?
        .replace("</", "<\\/");
    let option_names_json = serde_json::to_string(
        &options
            .iter()
            .map(|option| option.name.as_str())
            .collect::<Vec<_>>(),
    )
    .map_err(|e| NixDocError::Serialization(e.to_string()))?
    .replace("</", "<\\/");
    output.push_str(
        &SEARCH_SCRIPT_TEMPLATE
            .replace("__SEARCH_INDEX__", &search_index_json)
            .replace("__CATEGORY_INDEX__", &category_index_json)
            .replace("__OPTION_NAMES__", &option_names_json),
    );

    output.push_str("</body>\n</html>");

    Ok(output)
}
