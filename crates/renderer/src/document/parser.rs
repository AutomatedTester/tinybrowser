use std::cell::RefCell;
use std::rc::Rc;

use crate::dom::tree::NodeId;
use crate::html_parse::{DocumentHandle, HtmlParser, ParseChunk};
use crate::js::Script;
use crate::js::ScriptElementSource;
use crate::js::world::World;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Drive {
    Blocked,
    Idle,
    Finished,
}

// https://html.spec.whatwg.org/multipage/dynamic-markup-insertion.html#document-write-steps
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WriteError {
    // https://html.spec.whatwg.org/multipage/dynamic-markup-insertion.html#dom-document-write
    InvalidState,
    Overflow,
}

// https://html.spec.whatwg.org/multipage/parsing.html#creating-and-inserting-nodes
pub(crate) fn start(world: &Rc<RefCell<World>>, document: u32) {
    let store = Rc::clone(&world.borrow().runtime.documents);
    let parser = HtmlParser::new(DocumentHandle::new(store, document));
    world
        .borrow()
        .doc_mut()
        .state
        .html_parsers
        .insert(document, parser);
}

// https://html.spec.whatwg.org/multipage/dynamic-markup-insertion.html#script-created-parser
fn start_script_created(world: &Rc<RefCell<World>>, document: u32) {
    let store = Rc::clone(&world.borrow().runtime.documents);
    let parser = HtmlParser::script_created(DocumentHandle::new(store, document));
    world
        .borrow()
        .doc_mut()
        .state
        .html_parsers
        .insert(document, parser);
}

#[must_use]
pub(crate) fn has_parser(world: &Rc<RefCell<World>>, document: u32) -> bool {
    world
        .borrow()
        .doc()
        .state
        .html_parsers
        .contains_key(&document)
}

// https://html.spec.whatwg.org/multipage/dynamic-markup-insertion.html#script-created-parser
#[must_use]
pub(crate) fn network_open(world: &Rc<RefCell<World>>, document: u32) -> bool {
    world
        .borrow()
        .doc()
        .state
        .html_parsers
        .get(&document)
        .is_some_and(|parser| !parser.is_script_created())
}

// https://html.spec.whatwg.org/multipage/parsing.html#the-input-stream
pub(crate) fn push_network(world: &Rc<RefCell<World>>, document: u32, text: &str) {
    let world_ref = world.borrow();
    let doc = world_ref.doc();
    if let Some(parser) = doc.state.html_parsers.get(&document) {
        parser.push_network(text);
    }
}

// https://html.spec.whatwg.org/multipage/dynamic-markup-insertion.html#document-write-steps
pub(crate) fn write(
    world: &Rc<RefCell<World>>,
    document: u32,
    text: &str,
) -> Result<(), WriteError> {
    let (has_parser, mut blocked) = {
        let world_ref = world.borrow();
        let doc = world_ref.doc();
        if doc.state.throw_on_dynamic_markup_insertion > 0 {
            return Err(WriteError::InvalidState);
        }
        // https://html.spec.whatwg.org/multipage/dynamic-markup-insertion.html#active-parser-was-aborted
        if doc.state.active_parser_aborted {
            return Ok(());
        }
        (
            doc.state.html_parsers.contains_key(&document),
            doc.state.pending_blocking_script.is_some(),
        )
    };
    if !has_parser {
        // https://html.spec.whatwg.org/multipage/dynamic-markup-insertion.html#document-write-steps — the insertion point is undefined, so the open steps run (unless unload or destructive-write suppression).
        let suppressed = {
            let world_ref = world.borrow();
            let doc = world_ref.doc();
            doc.state.ignore_opens_during_unload > 0 || doc.state.ignore_destructive_writes > 0
        };
        if suppressed {
            return Ok(());
        }
        open(world, document)?;
        blocked = false;
    }
    let accepted = {
        let world_ref = world.borrow();
        let doc = world_ref.doc();
        doc.state
            .html_parsers
            .get(&document)
            .is_some_and(|parser| parser.push_script(text))
    };
    if !accepted {
        return Err(WriteError::Overflow);
    }
    // https://html.spec.whatwg.org/multipage/dynamic-markup-insertion.html#document-write-steps — process the string now unless a parsing-blocking script is loading.
    if !blocked {
        drive_script(world, document);
    }
    Ok(())
}

// https://html.spec.whatwg.org/multipage/dynamic-markup-insertion.html#document-open-steps
pub(crate) fn open(world: &Rc<RefCell<World>>, document: u32) -> Result<(), WriteError> {
    {
        let world_ref = world.borrow();
        let doc = world_ref.doc();
        if doc.state.throw_on_dynamic_markup_insertion > 0 {
            return Err(WriteError::InvalidState);
        }
        let has_parser = doc.state.html_parsers.contains_key(&document);
        // https://html.spec.whatwg.org/multipage/dynamic-markup-insertion.html#document-open-steps
        if has_parser && doc.state.script_nesting_level > 0 {
            return Ok(());
        }
        if doc.state.ignore_opens_during_unload > 0 || doc.state.active_parser_aborted {
            return Ok(());
        }
    }
    {
        let world_ref = world.borrow();
        let mut doc = world_ref.doc_mut();
        doc.state.html_parsers.remove(&document);
        doc.state.parser_end_pending.remove(&document);
        doc.state.active_parser_aborted = false;
        if doc.document == Some(document) {
            doc.state.pending_inline_script = None;
            doc.state.pending_blocking_script = None;
            doc.state.deferred_parser_scripts.clear();
            doc.state.current_script = None;
            doc.base_url = None;
            doc.parser_active = true;
            doc.stream_closed = false;
            doc.deferred_scripts.clear();
            doc.import_map.clear();
        }
    }
    if world.borrow().main_document_id() == Some(document) {
        world.borrow().clear_outbox_for_open();
        // https://html.spec.whatwg.org/multipage/dynamic-markup-insertion.html#document-open-steps
        world
            .borrow_mut()
            .set_main_ready_state(crate::ReadyState::Loading);
    }
    clear_children(world, document);
    start_script_created(world, document);
    Ok(())
}

// https://html.spec.whatwg.org/multipage/parsing.html#the-end
fn clear_children(world: &Rc<RefCell<World>>, document: u32) {
    let store = Rc::clone(&world.borrow().runtime.documents);
    let mut store = store.borrow_mut();
    let Some(parsed) = store.get_mut(document) else {
        return;
    };
    let root = parsed.document.base.root_node().id;
    let mut mutator = parsed.document.base.mutate();
    for child in mutator.child_ids(root) {
        mutator.remove_and_drop_node(child);
    }
    drop(mutator);
    parsed.document.side = crate::documents::SideTables::default();
    // https://html.spec.whatwg.org/multipage/parsing.html#the-initial-insertion-mode
    parsed.quirks_mode = markup5ever::interface::QuirksMode::NoQuirks;
}

// https://html.spec.whatwg.org/multipage/dynamic-markup-insertion.html#closing-the-input-stream
pub(crate) fn close(world: &Rc<RefCell<World>>, document: u32) -> Result<Drive, WriteError> {
    {
        let world_ref = world.borrow();
        let doc = world_ref.doc_mut();
        if doc.state.throw_on_dynamic_markup_insertion > 0 {
            return Err(WriteError::InvalidState);
        }
        // https://html.spec.whatwg.org/multipage/dynamic-markup-insertion.html#closing-the-input-stream — only a script-created parser is closed; a network parser ends with its stream.
        if !doc
            .state
            .html_parsers
            .get(&document)
            .is_some_and(HtmlParser::is_script_created)
        {
            return Ok(Drive::Finished);
        }
        // https://html.spec.whatwg.org/multipage/dynamic-markup-insertion.html#closing-the-input-stream — insert the explicit EOF, but wait for a pending parsing-blocking script.
        if doc.state.pending_blocking_script.is_some() {
            return Ok(Drive::Blocked);
        }
    }
    Ok(close_input(world, document))
}

// https://html.spec.whatwg.org/multipage/parsing.html#the-end
pub(crate) fn close_input(world: &Rc<RefCell<World>>, document: u32) -> Drive {
    {
        let world_ref = world.borrow();
        let mut doc = world_ref.doc_mut();
        let Some(parser) = doc.state.html_parsers.get_mut(&document) else {
            return Drive::Finished;
        };
        parser.close_network();
    }
    drive(world, document)
}

// https://html.spec.whatwg.org/multipage/parsing.html#the-input-stream
pub(crate) fn drive(world: &Rc<RefCell<World>>, document: u32) -> Drive {
    drive_input(world, document, Feed::All)
}

// https://html.spec.whatwg.org/multipage/dynamic-markup-insertion.html#document-write-steps
pub(crate) fn drive_script(world: &Rc<RefCell<World>>, document: u32) -> Drive {
    drive_input(world, document, Feed::ScriptOnly)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Feed {
    All,
    ScriptOnly,
}

fn drive_input(world: &Rc<RefCell<World>>, document: u32, feed: Feed) -> Drive {
    loop {
        if let Some(pending) = take_pending_inline_script(world, document) {
            if !prepare(world, document, pending) {
                return Drive::Blocked;
            }
            continue;
        }
        if world.borrow().doc().state.pending_blocking_script.is_some() {
            return Drive::Blocked;
        }
        let (chunk, closed) = {
            let world_ref = world.borrow();
            let doc = world_ref.doc();
            let Some(parser) = doc.state.html_parsers.get(&document) else {
                return Drive::Idle;
            };
            if parser.script_pending() {
                (parser.feed_script(), false)
            } else if feed == Feed::ScriptOnly {
                return Drive::Idle;
            } else {
                (parser.feed_network(), parser.network_closed())
            }
        };
        match chunk {
            ParseChunk::Script(node) => {
                if !prepare(world, document, node) {
                    return Drive::Blocked;
                }
            }
            ParseChunk::Idle => {
                if closed {
                    finish(world, document);
                    return Drive::Finished;
                }
                return Drive::Idle;
            }
        }
    }
}

fn take_pending_inline_script(
    world: &Rc<RefCell<World>>,
    document: u32,
) -> Option<blitz_traits::node_id::NodeId> {
    let world_ref = world.borrow();
    let mut doc = world_ref.doc_mut();
    match doc.state.pending_inline_script {
        Some((pending_document, node)) if pending_document == document => {
            doc.state.pending_inline_script = None;
            Some(node)
        }
        _ => None,
    }
}

// https://html.spec.whatwg.org/multipage/scripting.html#prepare-the-script-element
fn prepare(world: &Rc<RefCell<World>>, document: u32, node: blitz_traits::node_id::NodeId) -> bool {
    // https://html.spec.whatwg.org/multipage/document-lifecycle.html#the-document-object — inert documents never run scripts.
    if world.borrow().main_document_id() != Some(document) {
        return true;
    }
    let node = NodeId { document, node };
    let kind = {
        let world_ref = world.borrow();
        if world_ref.doc().sandbox.scripts_disabled() {
            return true;
        }
        crate::js::script_at(&world_ref, node)
    };
    // https://html.spec.whatwg.org/multipage/scripting.html#parser-inserted
    world.borrow_mut().mark_parser_inserted(node);
    match kind {
        Some(Script::Classic(ScriptElementSource::Inline { .. })) => {
            let Some(realm_context) = world.borrow().realm_context.clone() else {
                world.borrow().doc_mut().state.pending_inline_script = Some((document, node.node));
                return false;
            };
            // https://html.spec.whatwg.org/multipage/webappapis.html#run-a-classic-script
            realm_context.with(|ctx| {
                let _ = crate::js::prepare_classic_script(&ctx, node);
            });
            true
        }
        Some(Script::Classic(ScriptElementSource::Src(_))) => {
            // https://html.spec.whatwg.org/multipage/scripting.html#pending-parsing-blocking-script
            world.borrow().doc_mut().state.pending_blocking_script = Some(node);
            world.borrow_mut().queue_script(node);
            false
        }
        // https://html.spec.whatwg.org/multipage/scripting.html#list-of-scripts-that-will-execute-when-the-document-has-finished-parsing
        Some(Script::Module(_) | Script::ImportMap(_)) => {
            world
                .borrow()
                .doc_mut()
                .state
                .deferred_parser_scripts
                .push(node);
            true
        }
        None => true,
    }
}

// https://html.spec.whatwg.org/multipage/parsing.html#the-end
fn finish(world: &Rc<RefCell<World>>, document: u32) {
    let world_ref = world.borrow();
    let mut doc = world_ref.doc_mut();
    if let Some(parser) = doc.state.html_parsers.remove(&document) {
        parser.finish();
        if doc.document == Some(document) {
            doc.state.parser_end_pending.insert(document);
            doc.stream_closed = true;
        }
    }
}
