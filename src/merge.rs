use std::collections::{BTreeMap, BTreeSet};

use diffy::{ConflictStyle, IncompleteHunkStyle, MergeOptions};

use crate::{
    languages::LanguageHandler,
    syntax::{NodeKind, SemanticNode, SyntaxTree},
};

/// The merged source and whether manual conflict resolution is required.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MergeOutcome {
    pub text: String,
    pub has_conflicts: bool,
}

/// Merge source text structurally, falling back to a text merge on parse errors.
pub fn merge(handler: &dyn LanguageHandler, base: &str, ours: &str, theirs: &str) -> MergeOutcome {
    // Besides avoiding unnecessary parsing, these fast paths preserve every
    // byte when one side has not changed the file.
    if ours == theirs {
        return MergeOutcome {
            text: ours.to_owned(),
            has_conflicts: false,
        };
    }
    if base == ours {
        return MergeOutcome {
            text: theirs.to_owned(),
            has_conflicts: false,
        };
    }
    if base == theirs {
        return MergeOutcome {
            text: ours.to_owned(),
            has_conflicts: false,
        };
    }

    match (
        SyntaxTree::parse(handler, base),
        SyntaxTree::parse(handler, ours),
        SyntaxTree::parse(handler, theirs),
    ) {
        (Ok(base), Ok(ours), Ok(theirs)) => merge_trees(&base, &ours, &theirs),
        _ => text_merge(base, ours, theirs),
    }
}

fn merge_trees(base: &SyntaxTree, ours: &SyntaxTree, theirs: &SyntaxTree) -> MergeOutcome {
    let mut ids = BTreeSet::new();
    ids.extend(base.nodes.iter().map(|node| node.id.clone()));
    ids.extend(ours.nodes.iter().map(|node| node.id.clone()));
    ids.extend(theirs.nodes.iter().map(|node| node.id.clone()));

    let mut resolved = BTreeMap::new();
    let mut has_conflicts = false;
    for id in ids {
        let base_node = base.node(&id);
        let our_node = ours.node(&id);
        let their_node = theirs.node(&id);
        let resolution = resolve_node(base_node, our_node, their_node);
        has_conflicts |= resolution.has_conflicts;
        if let Some(node) = resolution.node {
            resolved.insert(id, node);
        }
    }

    let mut output = String::new();
    let mut emitted = BTreeSet::new();
    let our_order = merge_order(base, ours, theirs);
    let their_order = Vec::new();
    let base_gaps = gap_map(base);
    let our_gaps = gap_map(ours);
    let their_gaps = gap_map(theirs);

    // Preserve our declaration order and append their unique declarations in
    // their original relative order. Each gap stays beside its following node.
    for id in our_order.iter().chain(their_order.iter()) {
        if emitted.contains(id) {
            continue;
        }
        let Some(node) = resolved.get(id) else {
            continue;
        };
        let key = gap_key_for_id(id, ours, theirs, base);
        let gap = merge_gap(&key, &base_gaps, &our_gaps, &their_gaps);
        has_conflicts |= gap.has_conflicts;
        output.push_str(&gap.text);
        output.push_str(&node.text);
        emitted.insert(id.clone());
    }

    let trailing_key = last_gap_key(ours, theirs);
    let trailing = merge_gap(&trailing_key, &base_gaps, &our_gaps, &their_gaps);
    has_conflicts |= trailing.has_conflicts;
    output.push_str(&trailing.text);

    MergeOutcome {
        text: output,
        has_conflicts,
    }
}

struct NodeResolution {
    node: Option<SemanticNode>,
    has_conflicts: bool,
}

fn resolve_node(
    base: Option<&SemanticNode>,
    ours: Option<&SemanticNode>,
    theirs: Option<&SemanticNode>,
) -> NodeResolution {
    let unchanged = |left: Option<&SemanticNode>, right: Option<&SemanticNode>| {
        left.map(|node| &node.text) == right.map(|node| &node.text)
    };

    if unchanged(ours, theirs) {
        return clean(ours.cloned());
    }
    if ours.is_some_and(|node| node.kind == NodeKind::Import)
        && theirs.is_some_and(|node| node.kind == NodeKind::Import)
        && ours.map(|node| &node.id) == theirs.map(|node| &node.id)
    {
        // Import IDs normalize presentation-only differences such as quote
        // style and semicolons. Prefer our exact spelling when both sides add
        // or edit the same logical import.
        return clean(ours.cloned());
    }
    if unchanged(base, ours) {
        return clean(theirs.cloned());
    }
    if unchanged(base, theirs) {
        return clean(ours.cloned());
    }

    if let (Some(base), Some(ours), Some(theirs)) = (base, ours, theirs) {
        let merged = text_merge(&base.text, &ours.text, &theirs.text);
        NodeResolution {
            node: Some(SemanticNode {
                text: merged.text,
                ..ours.clone()
            }),
            has_conflicts: merged.has_conflicts,
        }
    } else {
        // Delete-versus-edit and incompatible add-add cases receive a localized
        // text conflict. An empty ancestor makes add-add deterministic.
        let merged = text_merge(
            base.map_or("", |node| node.text.as_str()),
            ours.map_or("", |node| node.text.as_str()),
            theirs.map_or("", |node| node.text.as_str()),
        );
        let template = ours.or(theirs).expect("one side must exist");
        NodeResolution {
            node: Some(SemanticNode {
                text: merged.text,
                ..template.clone()
            }),
            has_conflicts: true,
        }
    }
}

fn clean(node: Option<SemanticNode>) -> NodeResolution {
    NodeResolution {
        node,
        has_conflicts: false,
    }
}

fn ordered_ids(tree: &SyntaxTree) -> Vec<String> {
    tree.nodes.iter().map(|node| node.id.clone()).collect()
}

fn merge_order(base: &SyntaxTree, ours: &SyntaxTree, theirs: &SyntaxTree) -> Vec<String> {
    let mut order = ordered_ids(ours);
    for their_node in &theirs.nodes {
        if order.contains(&their_node.id) {
            continue;
        }
        let their_index = theirs
            .nodes
            .iter()
            .position(|node| node.id == their_node.id)
            .expect("node belongs to tree");
        let next_anchor = theirs.nodes[their_index + 1..]
            .iter()
            .find(|node| order.contains(&node.id))
            .map(|node| node.id.clone());
        if let Some(anchor) = next_anchor {
            let position = order
                .iter()
                .position(|id| id == &anchor)
                .expect("anchor belongs to order");
            order.insert(position, their_node.id.clone());
            continue;
        }

        let previous_anchor = theirs.nodes[..their_index]
            .iter()
            .rev()
            .find(|node| order.contains(&node.id))
            .map(|node| node.id.clone());
        if let Some(anchor) = previous_anchor {
            let position = order
                .iter()
                .position(|id| id == &anchor)
                .expect("anchor belongs to order");
            order.insert(position + 1, their_node.id.clone());
        } else if let Some(base_anchor) = base.nodes.first().map(|node| node.id.clone()) {
            let position = order.iter().position(|id| id == &base_anchor).unwrap_or(0);
            order.insert(position, their_node.id.clone());
        } else {
            order.push(their_node.id.clone());
        }
    }
    order
}

fn merge_gap(
    key: &GapKey,
    base: &BTreeMap<GapKey, &String>,
    ours: &BTreeMap<GapKey, &String>,
    theirs: &BTreeMap<GapKey, &String>,
) -> MergeOutcome {
    let empty = String::new();
    text_merge(
        base.get(key).unwrap_or(&&empty),
        ours.get(key).unwrap_or(&&empty),
        theirs.get(key).unwrap_or(&&empty),
    )
}

fn gap_key_for_id(id: &str, ours: &SyntaxTree, theirs: &SyntaxTree, base: &SyntaxTree) -> GapKey {
    // Prefer the side that introduced an addition. For existing declarations,
    // our anchors provide stable placement unless our side deleted the anchor.
    let source = if base.node(id).is_none() && ours.node(id).is_none() {
        theirs
    } else {
        ours
    };
    gap_key(source, id)
}

fn last_gap_key(ours: &SyntaxTree, theirs: &SyntaxTree) -> GapKey {
    let source = if ours.nodes.is_empty() && !theirs.nodes.is_empty() {
        theirs
    } else {
        ours
    };
    (source.nodes.last().map(|node| node.id.clone()), None)
}

fn gap_key(tree: &SyntaxTree, id: &str) -> GapKey {
    let index = tree.nodes.iter().position(|node| node.id == id);
    let previous = index
        .and_then(|index| index.checked_sub(1))
        .and_then(|index| tree.nodes.get(index))
        .map(|node| node.id.clone());
    (previous, Some(id.to_owned()))
}

type GapKey = (Option<String>, Option<String>);

fn gap_map(tree: &SyntaxTree) -> BTreeMap<GapKey, &String> {
    let mut map = BTreeMap::new();
    let mut previous = None;
    for (index, node) in tree.nodes.iter().enumerate() {
        let key = (previous, Some(node.id.clone()));
        map.insert(key, &tree.gaps[index]);
        previous = Some(node.id.clone());
    }
    map.insert((previous, None), &tree.trailing);
    map
}

fn text_merge(base: &str, ours: &str, theirs: &str) -> MergeOutcome {
    let mut options = MergeOptions::new();
    options
        .set_conflict_style(ConflictStyle::Merge)
        .set_incomplete_hunk_style(IncompleteHunkStyle::Git);
    match options.merge(base, ours, theirs) {
        Ok(text) => MergeOutcome {
            text,
            has_conflicts: false,
        },
        Err(text) => MergeOutcome {
            text,
            has_conflicts: true,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::{Language, handler};

    #[test]
    fn merges_independent_additions_at_the_same_location() {
        let base = "def existing():\n    return 0\n";
        let ours = "def existing():\n    return 0\n\ndef ours():\n    return 1\n";
        let theirs = "def existing():\n    return 0\n\ndef theirs():\n    return 2\n";
        let result = merge(handler(Language::Python), base, ours, theirs);
        assert!(!result.has_conflicts, "{}", result.text);
        assert!(result.text.contains("def ours():"));
        assert!(result.text.contains("def theirs():"));
    }

    #[test]
    fn merges_independent_edits() {
        let base = "def one():\n    return 1\n\ndef two():\n    return 2\n";
        let ours = "def one():\n    return 10\n\ndef two():\n    return 2\n";
        let theirs = "def one():\n    return 1\n\ndef two():\n    return 20\n";
        let result = merge(handler(Language::Python), base, ours, theirs);
        assert!(!result.has_conflicts);
        assert!(result.text.contains("return 10"));
        assert!(result.text.contains("return 20"));
    }

    #[test]
    fn deduplicates_identical_imports() {
        let base = "import os\n";
        let ours = "import os\nimport sys\n";
        let theirs = "import os\nimport sys\nimport json\n";
        let result = merge(handler(Language::Python), base, ours, theirs);
        assert!(!result.has_conflicts);
        assert_eq!(result.text.matches("import os").count(), 1);
        assert_eq!(result.text.matches("import sys").count(), 1);
        assert!(result.text.contains("import json"));
    }

    #[test]
    fn confines_a_real_conflict_to_its_function() {
        let base = "def one():\n    return 1\n\ndef two():\n    return 2\n";
        let ours = "def one():\n    return 10\n\ndef two():\n    return 2\n";
        let theirs = "def one():\n    return 100\n\ndef two():\n    return 2\n";
        let result = merge(handler(Language::Python), base, ours, theirs);
        assert!(result.has_conflicts);
        assert!(result.text.contains("<<<<<<<"));
        assert!(result.text.contains("return 10"));
        assert!(result.text.contains("return 100"));
        assert!(result.text.contains("def two():\n    return 2"));
    }

    #[test]
    fn deletes_when_the_other_side_is_unchanged() {
        let base = "def remove_me():\n    pass\n\ndef keep():\n    pass\n";
        let ours = "def keep():\n    pass\n";
        let result = merge(handler(Language::Python), base, ours, base);
        assert!(!result.has_conflicts);
        assert!(!result.text.contains("remove_me"));
        assert!(result.text.contains("def keep():"));
    }

    #[test]
    fn falls_back_for_invalid_syntax() {
        let result = merge(
            handler(Language::Python),
            "def x(:\n",
            "def x(:\n",
            "def x(:\n",
        );
        assert!(!result.has_conflicts);
        assert_eq!(result.text, "def x(:\n");
    }

    #[test]
    fn preserves_comments_and_blank_lines_around_declarations() {
        let base = "# header\n\ndef one():\n    return 1\n\n# two docs\ndef two():\n    return 2\n";
        let ours =
            "# header\n\ndef one():\n    return 10\n\n# two docs\ndef two():\n    return 2\n";
        let theirs =
            "# header\n\ndef one():\n    return 1\n\n# two docs\ndef two():\n    return 20\n";
        let result = merge(handler(Language::Python), base, ours, theirs);
        assert!(!result.has_conflicts, "{}", result.text);
        assert!(result.text.starts_with("# header\n\ndef one():"));
        assert!(result.text.contains("\n\n# two docs\ndef two():"));
    }

    #[test]
    fn delete_versus_edit_is_a_conflict() {
        let base = "def target():\n    return 1\n";
        let ours = "";
        let theirs = "def target():\n    return 2\n";
        let result = merge(handler(Language::Python), base, ours, theirs);
        assert!(result.has_conflicts);
        assert!(result.text.contains("<<<<<<<"));
        assert!(result.text.contains("return 2"));
    }

    #[test]
    fn duplicate_ids_use_text_fallback() {
        let base = "def same():\n    return 1\n\ndef same():\n    return 2\n";
        let ours = base.replace("return 1", "return 10");
        let theirs = base.replace("return 2", "return 20");
        let result = merge(handler(Language::Python), base, &ours, &theirs);
        assert!(!result.has_conflicts, "{}", result.text);
        assert!(result.text.contains("return 10"));
        assert!(result.text.contains("return 20"));
    }

    #[test]
    fn conflict_markers_have_line_boundaries_without_final_newline() {
        let base = "def calculate():\n    return 1";
        let ours = "def calculate():\n    return 10";
        let theirs = "def calculate():\n    return 100";
        let result = merge(handler(Language::Python), base, ours, theirs);
        assert!(result.has_conflicts);
        assert!(result.text.contains("<<<<<<< ours\n"));
        assert!(result.text.contains("\n=======\n"));
        assert!(result.text.contains("\n>>>>>>> theirs\n"));
        assert!(!result.text.contains("10======="));
        assert!(!result.text.contains("100>>>>>>>"));
    }

    #[test]
    fn inserts_their_declaration_before_its_original_next_neighbour() {
        let base = "def first():\n    return 1\n\ndef last():\n    return 3\n";
        let ours = "def first():\n    return 10\n\ndef last():\n    return 3\n";
        let theirs = "def first():\n    return 1\n\ndef middle():\n    return 2\n\ndef last():\n    return 3\n";
        let result = merge(handler(Language::Python), base, ours, theirs);
        assert!(!result.has_conflicts, "{}", result.text);
        let first = result.text.find("def first").unwrap();
        let middle = result.text.find("def middle").unwrap();
        let last = result.text.find("def last").unwrap();
        assert!(first < middle && middle < last, "{}", result.text);
    }

    #[test]
    fn merges_decorated_python_functions_independently() {
        let base = "@cache\ndef one():\n    return 1\n";
        let ours = "@cache\ndef one():\n    return 10\n";
        let theirs = "@cache\ndef one():\n    return 1\n\n@cache\ndef two():\n    return 2\n";
        let result = merge(handler(Language::Python), base, ours, theirs);
        assert!(!result.has_conflicts, "{}", result.text);
        assert!(result.text.contains("return 10"));
        assert!(result.text.contains("@cache\ndef two():"));
    }

    #[test]
    fn deduplicates_javascript_import_quote_styles() {
        let base = "const value = 1;\n";
        let ours = "import value from \"value\";\nconst value = 1;\n";
        let theirs = "import value from 'value';\nconst value = 1;\n";
        let result = merge(handler(Language::JavaScript), base, ours, theirs);
        assert!(!result.has_conflicts, "{}", result.text);
        assert_eq!(result.text.matches("import value").count(), 1);
    }

    #[test]
    fn import_kind_is_stable() {
        let node = SemanticNode {
            id: "import:x".into(),
            kind: NodeKind::Import,
            text: "import x\n".into(),
            start_byte: 0,
            end_byte: 9,
        };
        assert_eq!(node.kind, NodeKind::Import);
    }
}
