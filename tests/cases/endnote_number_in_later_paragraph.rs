//! 미주 번호는 미주 안에서 번호 control(`autoNum`/`atno`)이 있는 자리에 그린다.
//!
//! 번호 control 은 문단 글자 흐름의 확장 컨트롤(HWP 5.0 표 6 코드 18, OWPML `hp:run` 안
//! `hp:ctrl`)이므로 미주의 어느 문단에나 올 수 있다. 여러 문항을 한 미주에 담아 첫 문단이
//! 머리글이고 번호가 뒤 문단 앞에 있는 문서에서, 번호를 첫 문단 앞에 붙이고 control 자리를
//! 비워 두지 않아야 한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::wasm_api::HwpDocument;

/// 본문 "본문" 뒤에 미주 하나를 둔 빈 문서를 만들고, `edit` 로 미주 문단을 바꾼 뒤
/// HWPX 로 저장해 다시 연 문서의 모든 그린 줄을 돌려준다.
fn drawn_lines(edit: impl FnOnce(&mut Vec<Paragraph>)) -> Vec<String> {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "본문").unwrap();
    doc.insert_endnote_native(0, 0, 2).unwrap();

    let mut model = doc.document().clone();
    let note = model.sections[0].paragraphs[0]
        .controls
        .iter_mut()
        .find_map(|control| match control {
            Control::Endnote(note) => Some(note),
            _ => None,
        })
        .expect("미주");
    edit(&mut note.paragraphs);
    doc.set_document(model);
    let saved = doc.export_hwpx_native().expect("HWPX 저장");
    let doc = HwpDocument::from_bytes(&saved).expect("HWPX 열기");

    let mut lines = Vec::new();
    for page in 0..doc.page_count() {
        let tree = doc.build_page_render_tree(page).expect("render tree");
        collect_lines(&tree.root, &mut lines);
    }
    lines
}

fn collect_lines(node: &RenderNode, lines: &mut Vec<String>) {
    if let RenderNodeType::TextLine(_) = node.node_type {
        let line: String = node
            .children
            .iter()
            .filter_map(|child| match &child.node_type {
                RenderNodeType::TextRun(run) => {
                    Some(run.display_text.as_deref().unwrap_or(&run.text))
                }
                _ => None,
            })
            .collect();
        if !line.is_empty() {
            lines.push(line);
        }
        return;
    }
    for child in &node.children {
        collect_lines(child, lines);
    }
}

const SECOND_LINE_TOP_HU: i32 = 1600;

/// 번호 문단 앞에 번호 control 없는 머리글 문단을 둔다.
fn with_heading(paragraphs: &mut Vec<Paragraph>) {
    let mut heading = Paragraph::new_empty_like(&paragraphs[0]);
    heading.insert_text_at(0, "[1~2]");
    paragraphs.insert(0, heading);
    paragraphs[1].line_segs[0].vertical_pos = SECOND_LINE_TOP_HU;
}

fn note_lines(lines: &[String]) -> Vec<&str> {
    lines
        .iter()
        .map(String::as_str)
        .filter(|line| line.contains("[1~2]") || line.contains("정답"))
        .collect()
}

#[test]
fn number_is_drawn_where_the_control_stands_in_a_later_paragraph() {
    let lines = drawn_lines(|paragraphs| {
        paragraphs[0].insert_text_at(2, "정답");
        with_heading(paragraphs);
    });
    assert_eq!(note_lines(&lines), ["[1~2]", "1) 정답"], "{lines:?}");
}

#[test]
fn leading_number_of_the_first_paragraph_is_drawn_once() {
    let lines = drawn_lines(|paragraphs| {
        paragraphs[0].insert_text_at(2, "정답");
    });
    assert_eq!(note_lines(&lines), ["1) 정답"], "{lines:?}");
}
