//! 관계형: 저장 줄 위치가 없는 미주 문단의 「다음 문단과 함께」(keep_with_next) — 제목과 다음
//! 문단의 첫 단위가 같은 단에 놓인다.
//!
//! 입력 `samples/issue8521/keep_with_next_endnote.hwpx` 는 합성 문서(`linesegarray` 없음)다. 미주
//! 하나에 keepWithNext=1 제목 24개가 있고, 홀수 제목 뒤는 여러 줄 글 문단, 짝수 제목 뒤는 글자처럼
//! 취급 표 문단이다. 수정 전 rhwp 는 `[heading 5]`(뒤 글 문단)와 `[heading 18]`(뒤 표 문단)을 쪽
//! 끝에 홀로 남겼다.

use std::collections::HashMap;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;

const FIXTURE: &str = "samples/issue8521/keep_with_next_endnote.hwpx";
const HEADING_COUNT: usize = 24;

fn core() -> DocumentCore {
    let bytes = std::fs::read(FIXTURE).unwrap_or_else(|error| panic!("{FIXTURE}: {error}"));
    DocumentCore::from_bytes(&bytes).expect("fixture 를 연다")
}

fn endnote_paragraphs(core: &DocumentCore) -> &[Paragraph] {
    core.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(|paragraph| &paragraph.controls)
        .find_map(|control| match control {
            Control::Endnote(note) => Some(note.paragraphs.as_slice()),
            _ => None,
        })
        .expect("미주")
}

fn headings(core: &DocumentCore) -> Vec<usize> {
    let shapes = &core.document().doc_info.para_shapes;
    endnote_paragraphs(core)
        .iter()
        .enumerate()
        .filter(|(_, p)| shapes[usize::from(p.para_shape_id)].attr1 & (1 << 17) != 0)
        .map(|(index, _)| index)
        .collect()
}

/// 미주 문단 순번마다 처음 놓인 단의 순서 번호.
fn first_columns(core: &DocumentCore) -> HashMap<usize, usize> {
    let dump = core.dump_page_items_json(None);
    let mut columns = HashMap::new();
    for (column, content) in dump
        .as_array()
        .expect("쪽 목록")
        .iter()
        .flat_map(|page| page["columns"].as_array().expect("단 목록"))
        .enumerate()
    {
        for item in content["items"].as_array().expect("항목 목록") {
            if let Some(index) = item["endnoteSource"]["noteParaIndex"].as_u64() {
                columns
                    .entry(usize::try_from(index).expect("미주 문단 순번"))
                    .or_insert(column);
            }
        }
    }
    columns
}

#[test]
fn fixture_has_unstored_keep_with_next_endnote_headings() {
    let core = core();
    assert_eq!(headings(&core).len(), HEADING_COUNT);
    assert!(endnote_paragraphs(&core)
        .iter()
        .all(|paragraph| paragraph.line_segs.is_empty()));
}

#[test]
fn keep_with_next_endnote_heading_shares_column_with_following_paragraph() {
    let core = core();
    let columns = first_columns(&core);
    for heading in headings(&core) {
        assert_eq!(
            columns[&heading],
            columns[&(heading + 1)],
            "미주 문단 {heading} 은 다음 문단과 같은 단에 있어야 한다"
        );
    }
}

#[test]
fn keep_with_next_endnote_heading_stays_when_following_first_line_fits() {
    let core = core();
    let paragraphs = endnote_paragraphs(&core);
    assert_eq!(paragraphs[35].text, "[heading 9]");
    let columns = first_columns(&core);
    assert_eq!(columns[&35], columns[&34]);
}
