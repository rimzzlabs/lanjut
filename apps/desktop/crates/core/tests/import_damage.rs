//! Broken and hostile PDFs give an error, never a panic and never a wait.

mod common;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use lanjut_core::import::{Failure, MAX_PDF_BYTES, read_pdf};
use lopdf::encryption::{EncryptionState, EncryptionVersion, Permissions};

static PANICS: AtomicUsize = AtomicUsize::new(0);

/// Reads a file, and fails where the reader broke or took too long. The
/// reader turns a panic into an error, so a hook has to count them.
fn read(pdf: Vec<u8>) -> Result<String, Failure> {
    static HOOK: std::sync::Once = std::sync::Once::new();
    HOOK.call_once(|| {
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if std::thread::current().name() == Some("pdf-import") {
                PANICS.fetch_add(1, Ordering::SeqCst);
            }
            before(info);
        }));
    });
    let started = Instant::now();
    let read = read_pdf(pdf);
    assert!(started.elapsed() < Duration::from_secs(20), "too slow");
    assert_eq!(PANICS.load(Ordering::SeqCst), 0, "a panic");
    read.map(|read| read.text)
}

/// A PDF of the given objects. The first is the catalog, and the second the
/// page tree.
fn file(objects: &[Vec<u8>]) -> Vec<u8> {
    let mut pdf = b"%PDF-1.7\n".to_vec();
    let mut places = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        places.push(pdf.len());
        pdf.extend(format!("{} 0 obj\n", index + 1).bytes());
        pdf.extend(object);
        pdf.extend(b"\nendobj\n");
    }
    let start = pdf.len();
    let size = objects.len() + 1;
    pdf.extend(format!("xref\n0 {size}\n0000000000 65535 f \n").bytes());
    for place in places {
        pdf.extend(format!("{place:010} 00000 n \n").bytes());
    }
    pdf.extend(
        format!("trailer << /Size {size} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF").bytes(),
    );
    pdf
}

fn stream(entries: &str, data: &[u8]) -> Vec<u8> {
    let mut object = format!("<< /Length {} {entries} >>\nstream\n", data.len()).into_bytes();
    object.extend(data);
    object.extend(b"\nendstream");
    object
}

/// One page with this content, and further objects from number 5 on.
fn page(content: Vec<u8>, forms: &str, more: Vec<Vec<u8>>) -> Vec<u8> {
    let resources = format!(
        "/Resources << /Font << /F0 << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> >> /XObject << {forms} >> >>"
    );
    let mut objects = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Count 1 /Kids [3 0 R] >>".to_vec(),
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 600 800] /Contents 4 0 R {resources} >>"
        )
        .into_bytes(),
        content,
    ];
    objects.extend(more);
    file(&objects)
}

const HELLO: &[u8] = b"BT /F0 12 Tf 50 700 Td (Hello) Tj ET";

fn flate(data: &[u8]) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec_zlib(data, 6)
}

#[test]
fn reads_a_plain_file() {
    assert_eq!(
        read(page(stream("", HELLO), "", vec![])),
        Ok("Hello".into())
    );
    let packed = stream("/Filter /FlateDecode", &flate(HELLO));
    assert_eq!(read(page(packed, "", vec![])), Ok("Hello".into()));
}

#[test]
fn tells_apart_why_a_file_gives_nothing() {
    assert_eq!(read(Vec::new()), Err(Failure::Error));
    assert_eq!(read(b"not a PDF at all".to_vec()), Err(Failure::Error));
    assert_eq!(read(vec![0; 100_000]), Err(Failure::Error));
    assert_eq!(read(vec![b' '; MAX_PDF_BYTES + 1]), Err(Failure::Error));
    let drawing = page(stream("", b"0 0 100 100 re f"), "", vec![]);
    assert_eq!(read(drawing), Err(Failure::Empty));
}

fn locked(owner: &str, user: &str) -> Vec<u8> {
    let resume = common::resume("en");
    let pdf = lanjut_core::pdf::to_pdf(&resume).unwrap();
    let mut document = lopdf::Document::load_mem(&pdf).unwrap();
    let id = lopdf::Object::string_literal("0123456789abcdef");
    document.trailer.set("ID", vec![id.clone(), id]);
    let state = EncryptionState::try_from(EncryptionVersion::V2 {
        document: &document,
        owner_password: owner,
        user_password: user,
        key_length: 128,
        permissions: Permissions::all(),
    });
    document.encrypt(&state.unwrap()).unwrap();
    let mut bytes = Vec::new();
    document.save_to(&mut bytes).unwrap();
    bytes
}

#[test]
fn says_that_a_file_needs_a_password() {
    assert_eq!(read(locked("owner", "user")), Err(Failure::Encrypted));
    // A file that only limits what a reader may do opens without a password.
    let open = read(locked("owner", "")).unwrap();
    let resume = common::resume("en");
    let plain = read(lanjut_core::pdf::to_pdf(&resume).unwrap()).unwrap();
    assert_eq!(open, plain);
}

#[test]
fn stops_at_a_file_that_unpacks_without_end() {
    let zeros = flate(&vec![b' '; 200 * 1024 * 1024]);
    assert!(zeros.len() < 1024 * 1024);
    let bomb = stream("/Filter /FlateDecode", &zeros);
    assert_eq!(read(page(bomb, "", vec![])), Err(Failure::Error));

    // The same, packed again, so that the first layer is small.
    let twice = stream("/Filter [/FlateDecode /FlateDecode]", &flate(&zeros));
    assert_eq!(read(page(twice, "", vec![])), Err(Failure::Error));

    // Written in hexadecimal digits.
    let mut digits: String = zeros.iter().map(|byte| format!("{byte:02x}")).collect();
    digits.push('>');
    let hex = stream("/Filter [/ASCIIHexDecode /FlateDecode]", digits.as_bytes());
    assert_eq!(read(page(hex, "", vec![])), Err(Failure::Error));

    // Many streams that are each below the limit.
    let part = flate(&vec![b' '; 100 * 1024 * 1024]);
    let parts = vec![stream("/Filter /FlateDecode", &part); 12];
    let many = page(stream("", HELLO), "", parts);
    assert_eq!(read(many), Err(Failure::Error));
}

#[test]
fn stops_at_forms_that_call_each_other() {
    // A form that draws itself.
    let own = stream("/Type /XObject /Subtype /Form", b"/X0 Do");
    let content = [HELLO, b" /X0 Do"].concat();
    let circle = page(stream("", &content), "/X0 5 0 R", vec![own]);
    assert_eq!(read(circle), Ok("Hello".into()));

    // Each form draws the next one ten times: ten to the power of twenty.
    let forms: Vec<Vec<u8>> = (0..20)
        .map(|index| {
            let next = format!("/X{} Do ", index + 1).repeat(10);
            let content = if index == 19 {
                HELLO.to_vec()
            } else {
                next.into_bytes()
            };
            stream("/Type /XObject /Subtype /Form", &content)
        })
        .collect();
    let names: String = (0..20)
        .map(|index| format!("/X{index} {} 0 R ", index + 5))
        .collect();
    let tower = page(stream("", b"/X0 Do"), &names, forms);
    assert_eq!(read(tower), Err(Failure::Error));
}

#[test]
fn stands_deep_nesting_and_loops() {
    for open in ["[", "<<", "(", "<< /A "] {
        _ = read(page(open.repeat(500_000).into_bytes(), "", vec![]));
        let content = [HELLO, open.repeat(500_000).as_bytes()].concat();
        _ = read(page(stream("", &content), "", vec![]));
    }
    // Streams that all say that they begin here.
    _ = read(page("stream\n".repeat(1_000_000).into_bytes(), "", vec![]));
    _ = read(page(
        "stream\nx\u{1}".repeat(900_000).into_bytes(),
        "",
        vec![],
    ));
    _ = read("endstream obj <<".repeat(500_000).into_bytes());
    _ = read("1 0 obj ".repeat(1_000_000).into_bytes());
    // A page tree and a parent that go round, and a list that is itself.
    let round = file(&[
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Count 9 /Kids [2 0 R 3 0 R 2 0 R] /Parent 2 0 R >>".to_vec(),
        b"<< /Type /Page /Parent 3 0 R /Contents [4 0 R 4 0 R 3 0 R] /MediaBox 3 0 R /Annots 5 0 R >>"
            .to_vec(),
        b"4 0 R".to_vec(),
        b"[5 0 R 5 0 R]".to_vec(),
    ]);
    assert!(read(round).is_err());
}

/// A map from each code to a text, with ranges as large as they can be.
#[test]
fn stops_at_endless_ranges() {
    let map = "beginbfrange <00000000> <FFFFFFFF> <0041> endbfrange \
               begincidrange <00000000> <FFFFFFFF> 0 endcidrange endcmap";
    let descriptor = "<< /Type /FontDescriptor /FontName /X >>";
    let fonts = [
        format!(
            "<< /Type /Font /Subtype /Type1 /BaseFont /X /ToUnicode 6 0 R /FirstChar 4294967295 /Widths [1 1] /FontDescriptor {descriptor} >>"
        ),
        format!(
            "<< /Type /Font /Subtype /Type0 /Encoding 6 0 R /DescendantFonts [<< /Subtype /CIDFontType2 /BaseFont /X /W [0 4294967295 5 0 4294967295 7] /FontDescriptor {descriptor} >>] >>"
        ),
    ];
    for font in fonts {
        let mut objects = vec![
            b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
            b"<< /Type /Pages /Count 1 /Kids [3 0 R] >>".to_vec(),
            b"<< /Type /Page /Parent 2 0 R /Contents 4 0 R /MediaBox [0 0 600 800] /Resources << /Font << /F0 5 0 R >> >> >>".to_vec(),
            stream("", HELLO),
        ];
        objects.push(font.into_bytes());
        objects.push(stream("", map.as_bytes()));
        _ = read(file(&objects));
    }
}

fn next(seed: &mut u64) -> usize {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 8) as usize
}

/// Whole files with random damage. `DAMAGE_ROUNDS` runs more of them.
#[test]
fn stands_random_damage() {
    let rounds = std::env::var("DAMAGE_ROUNDS").ok();
    let rounds = rounds.and_then(|rounds| rounds.parse().ok()).unwrap_or(600);
    let mut files: Vec<Vec<u8>> = common::lines("import-pdfs")
        .iter()
        .take(60)
        .map(|case| common::text(case, "pdf").chars().map(|c| c as u8).collect())
        .collect();
    let mut resume = common::resume("en");
    files.push(lanjut_core::pdf::to_pdf(&resume).unwrap());
    resume.template_id = "kode".into();
    files.push(lanjut_core::pdf::to_pdf(&resume).unwrap());
    files.push(locked("owner", ""));
    let mut seed = 0x2545_f491_4f6c_dd1d;
    let pieces: [&[u8]; 14] = [
        b"-1",
        b"99999999999",
        b"<<",
        b">>",
        b"[",
        b"]",
        b"(",
        b" 0 R",
        b"/",
        b"null",
        b"\xff\xff",
        b"stream\n",
        b"1e999",
        b"0",
    ];
    let mut readable = 0;
    for _ in 0..rounds {
        let mut pdf = files[next(&mut seed) % files.len()].clone();
        for _ in 0..1 + next(&mut seed) % 12 {
            let at = next(&mut seed) % pdf.len();
            match next(&mut seed) % 5 {
                0 => pdf[at] = next(&mut seed) as u8,
                1 => pdf.truncate(at.max(1)),
                2 => {
                    let piece = pieces[next(&mut seed) % pieces.len()];
                    pdf.splice(at..at, piece.iter().copied());
                }
                3 => {
                    let end = (at + next(&mut seed) % 40).min(pdf.len());
                    pdf.drain(at..end);
                }
                _ => {
                    let from = next(&mut seed) % pdf.len();
                    let copied = pdf[from..(from + 200).min(pdf.len())].to_vec();
                    pdf.splice(at..at, copied);
                }
            }
            if pdf.is_empty() {
                break;
            }
        }
        readable += usize::from(read(pdf).is_ok());
    }
    assert!(readable > 0);
}
