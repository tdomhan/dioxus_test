use dioxus::prelude::*;

// Simulate TreeInstanceId - a context value that should change when switching trees
#[derive(Clone, Copy, Debug, PartialEq)]
struct TreeInstanceId(u32);

// BlockId - a reactive prop that changes and triggers re-rendering
#[derive(Clone, Copy, Debug, PartialEq)]
struct BlockId(u32);

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    // State to toggle between two different "trees"
    let mut current_tree = use_signal(|| 1u32);

    rsx! {
        div {
            style: "padding: 20px; font-family: monospace;",

            h1 { "Context Hook Recycling Bug Demo" }

            p {
                style: "margin: 20px 0;",
                "This demonstrates the bug where hooks are recycled when components appear at the same tree position."
            }

            p {
                style: "margin: 20px 0; padding: 15px; background: #fff3cd; border: 1px solid #ffc107;",
                strong { "Key insight: " }
                "The child components receive a reactive prop (BlockId) that changes, causing them to re-render. "
                "However, use_context() STILL returns the stale, recycled TreeInstanceId for nodes appearing at the same tree position."
            }

            button {
                style: "padding: 10px 20px; font-size: 16px; margin-bottom: 20px; cursor: pointer;",
                onclick: move |_| {
                    // Toggle between tree 1 and tree 2
                    current_tree.set(if current_tree() == 1 { 2 } else { 1 });
                },
                "Switch Tree (Current: Tree {current_tree})"
            }

            div {
                style: "border: 2px solid #333; padding: 20px; margin: 10px 0;",

                h2 { "Current Tree: {current_tree}" }

                // Provide different context based on which tree is active
                // Both trees render a TreeView at the same position
                if current_tree() == 1 {
                    TreeView { tree_id: TreeInstanceId(1), root_block: BlockId(100) }
                } else {
                    TreeView { tree_id: TreeInstanceId(2), root_block: BlockId(200) }
                }
            }

            div {
                style: "margin-top: 20px; padding: 15px; background: #f0f0f0;",
                h3 { "Expected Behavior:" }
                p { "When you switch trees, the BlockId prop changes (100→200 or 200→100), triggering a re-render." }
                p { "🐛 Bug: Even during re-render, use_context() returns the CACHED (stale) TreeInstanceId from the recycled hook." }
                p { "✅ Fix: consume_context() always reads the current value from the provider, even though it's not reactive." }
            }
        }
    }
}

#[component]
fn TreeView(tree_id: TreeInstanceId, root_block: BlockId) -> Element {
    // Provide the tree instance ID as context
    provide_context(tree_id);

    rsx! {
        div {
            style: "padding: 10px; background: #e8f4f8;",

            h3 { "Tree ID from Provider: {tree_id.0}" }
            h4 { "Root Block ID: {root_block.0}" }

            // Pass the root_block as a reactive prop
            // When we switch trees, this prop changes (100→200 or 200→100)
            // causing the child to re-render
            ChildWithUseContext { block_id: root_block }
            ChildWithConsumeContext { block_id: root_block }
        }
    }
}

#[component]
fn ChildWithUseContext(block_id: BlockId) -> Element {
    // ❌ BUG: use_context() caches the value in a hook
    // Even though block_id changes and triggers a re-render,
    // the cached TreeInstanceId from the recycled hook is still returned!
    let tree_id: TreeInstanceId = use_context();

    rsx! {
        div {
            style: "margin: 10px 0; padding: 15px; border: 2px solid #ff6b6b; background: #ffe0e0;",
            h4 { style: "color: #c92a2a;", "❌ Child using use_context()" }
            p { "Block ID (reactive prop): {block_id.0}" }
            p { "Tree ID (from use_context): {tree_id.0}" }
            p {
                style: "font-size: 12px; color: #666;",
                "Block ID updates correctly, but Tree ID is STALE from the recycled hook!"
            }
        }
    }
}

#[component]
fn ChildWithConsumeContext(block_id: BlockId) -> Element {
    // ✅ FIX: consume_context() re-reads the context from the provider
    // Even though it's not reactive, when block_id changes and causes a re-render,
    // consume_context() fetches the current value instead of using a cached one
    let tree_id: TreeInstanceId = consume_context();

    rsx! {
        div {
            style: "margin: 10px 0; padding: 15px; border: 2px solid #51cf66; background: #d3f9d8;",
            h4 { style: "color: #2b8a3e;", "✅ Child using consume_context()" }
            p { "Block ID (reactive prop): {block_id.0}" }
            p { "Tree ID (from consume_context): {tree_id.0}" }
            p {
                style: "font-size: 12px; color: #666;",
                "Both Block ID and Tree ID update correctly!"
            }
        }
    }
}
