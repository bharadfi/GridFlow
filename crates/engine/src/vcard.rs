//! vCard (`.vcf`) contacts as spreadsheet rows.
//!
//! Opening a `.vcf` turns every contact into a row of a "Contacts" sheet (one column per field);
//! saving a sheet as `.vcf` writes one vCard 3.0 per row, using the header row to find the fields.
//! vCard 2.1, 3.0 and 4.0 files are read: folded lines are unfolded, quoted-printable values are
//! decoded and the first value of each repeated property is used for the numbered columns.

use gridcraft_model::Workbook;

/// The columns of a contacts sheet, in order. The header names are also what [`from_sheet`] looks for.
pub const COLUMNS: [&str; 18] = [
    "Full Name",
    "First Name",
    "Last Name",
    "Organization",
    "Title",
    "Email",
    "Email 2",
    "Phone",
    "Phone 2",
    "Phone 3",
    "Street",
    "City",
    "State",
    "Postal Code",
    "Country",
    "Website",
    "Birthday",
    "Notes",
];

/// One contact: a value per column of [`COLUMNS`].
pub type Contact = [String; 18];

/// Reads every contact in `text`. Text that holds no vCard gives an empty list.
pub fn parse(text: &str) -> Vec<Contact> {
    let mut out = Vec::new();
    let mut current: Option<Contact> = None;
    let mut counts = [0usize; 3];
    for line in unfold(text) {
        let Some((head, value)) = line.split_once(':') else { continue };
        let mut parts = head.split(';');
        let name = parts.next().unwrap_or_default().rsplit('.').next().unwrap_or_default().to_ascii_uppercase();
        let params: Vec<String> = parts.map(|p| p.to_ascii_uppercase()).collect();
        match name.as_str() {
            "BEGIN" if value.trim().eq_ignore_ascii_case("VCARD") => {
                current = Some(Default::default());
                counts = [0; 3];
                continue;
            }
            "END" if value.trim().eq_ignore_ascii_case("VCARD") => {
                if let Some(mut c) = current.take() {
                    if c[0].is_empty() {
                        c[0] = [c[1].as_str(), c[2].as_str()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" ");
                    }
                    if c.iter().any(|v| !v.is_empty()) {
                        out.push(c);
                    }
                }
                continue;
            }
            _ => {}
        }
        let Some(contact) = current.as_mut() else { continue };
        let value = decode(value, &params);
        match name.as_str() {
            "FN" => contact[0] = unescape(&value),
            "N" => {
                let f: Vec<&str> = split_unescaped(&value, ';');
                contact[2] = unescape(f.first().copied().unwrap_or_default());
                contact[1] = unescape(f.get(1).copied().unwrap_or_default());
            }
            "ORG" => contact[3] = unescape(split_unescaped(&value, ';').first().copied().unwrap_or_default()),
            "TITLE" => contact[4] = unescape(&value),
            "EMAIL" => {
                if counts[0] < 2 {
                    contact[5 + counts[0]] = unescape(&value);
                    counts[0] += 1;
                }
            }
            "TEL" => {
                if counts[1] < 3 {
                    contact[7 + counts[1]] = unescape(value.trim_start_matches("tel:"));
                    counts[1] += 1;
                }
            }
            "ADR" if counts[2] == 0 => {
                let f: Vec<&str> = split_unescaped(&value, ';');
                let get = |i: usize| unescape(f.get(i).copied().unwrap_or_default());
                contact[10] = get(2);
                contact[11] = get(3);
                contact[12] = get(4);
                contact[13] = get(5);
                contact[14] = get(6);
                counts[2] += 1;
            }
            "URL" if contact[15].is_empty() => contact[15] = unescape(&value),
            "BDAY" => contact[16] = unescape(&value),
            "NOTE" => contact[17] = unescape(&value),
            _ => {}
        }
    }
    out
}

/// The contacts of `text` as CSV text (a header row, then one row per contact).
pub fn to_csv(text: &str) -> String {
    let mut csv = COLUMNS.iter().map(|c| quote(c)).collect::<Vec<_>>().join(",");
    csv.push('\n');
    for c in parse(text) {
        csv.push_str(&c.iter().map(|v| quote(v)).collect::<Vec<_>>().join(","));
        csv.push('\n');
    }
    csv
}

/// One vCard 3.0 per row of the active sheet. The first row names the columns (any of
/// [`COLUMNS`], in any order, case-insensitively; "Name", "Mobile" and "E-mail" also work). A sheet
/// without such a header uses its first column as the full name. Empty rows are skipped.
pub fn from_sheet(wb: &Workbook) -> String {
    let Some(sheet) = wb.sheet(wb.active_sheet()) else { return String::new() };
    let rows = display_rows(wb, sheet);
    let mut it = rows.into_iter();
    let Some(first) = it.next() else { return String::new() };
    let index = |names: &[&str]| first.iter().position(|h| names.iter().any(|n| h.trim().eq_ignore_ascii_case(n)));
    let has_header = COLUMNS.iter().any(|c| index(&[c]).is_some()) || index(&["Name", "Mobile", "E-mail"]).is_some();
    let columns: [Option<usize>; 18] = if has_header {
        [
            index(&["Full Name", "Name"]),
            index(&["First Name", "Given Name"]),
            index(&["Last Name", "Surname", "Family Name"]),
            index(&["Organization", "Company"]),
            index(&["Title", "Job Title"]),
            index(&["Email", "E-mail"]),
            index(&["Email 2", "E-mail 2"]),
            index(&["Phone", "Mobile"]),
            index(&["Phone 2"]),
            index(&["Phone 3"]),
            index(&["Street"]),
            index(&["City"]),
            index(&["State"]),
            index(&["Postal Code", "Zip"]),
            index(&["Country"]),
            index(&["Website", "URL"]),
            index(&["Birthday"]),
            index(&["Notes", "Note"]),
        ]
    } else {
        let mut c = [None; 18];
        c[0] = Some(0);
        c
    };
    let data: Vec<Vec<String>> = if has_header { it.collect() } else { std::iter::once(first).chain(it).collect() };
    let mut out = String::new();
    for row in data {
        let get = |i: usize| columns[i].and_then(|c| row.get(c)).map(|s| s.trim().to_string()).unwrap_or_default();
        if (0..18).all(|i| get(i).is_empty()) {
            continue;
        }
        let (full, first_name, last) = (get(0), get(1), get(2));
        let full = if full.is_empty() { [first_name.as_str(), last.as_str()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" ") } else { full };
        out.push_str("BEGIN:VCARD\r\nVERSION:3.0\r\n");
        out.push_str(&format!("FN:{}\r\n", escape(&full)));
        out.push_str(&format!("N:{};{};;;\r\n", escape(&last), escape(&first_name)));
        let simple = |out: &mut String, key: &str, v: String| {
            if !v.is_empty() {
                out.push_str(&format!("{key}:{}\r\n", escape(&v)));
            }
        };
        simple(&mut out, "ORG", get(3));
        simple(&mut out, "TITLE", get(4));
        for i in [5, 6] {
            simple(&mut out, "EMAIL;TYPE=INTERNET", get(i));
        }
        for i in [7, 8, 9] {
            simple(&mut out, "TEL", get(i));
        }
        if (10..=14).any(|i| !get(i).is_empty()) {
            out.push_str(&format!("ADR:;;{};{};{};{};{}\r\n", escape(&get(10)), escape(&get(11)), escape(&get(12)), escape(&get(13)), escape(&get(14))));
        }
        simple(&mut out, "URL", get(15));
        simple(&mut out, "BDAY", get(16));
        simple(&mut out, "NOTE", get(17));
        out.push_str("END:VCARD\r\n");
    }
    out
}

/// The sheet's used rows as displayed text, one list per row.
fn display_rows(wb: &Workbook, sheet: &gridcraft_model::Sheet) -> Vec<Vec<String>> {
    let Some(r) = sheet.used_range() else { return Vec::new() };
    (0..=r.end.row)
        .map(|row| (0..=r.end.col).map(|col| crate::display::value_text(wb, sheet, gridcraft_core::CellRef::new(row, col))).collect())
        .collect()
}

/// Joins folded lines (a line that starts with a space or tab continues the one before) and quoted-printable soft breaks.
fn unfold(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut soft = false;
    for raw in text.trim_start_matches('\u{feff}').lines() {
        if soft {
            if let Some(last) = lines.last_mut() {
                last.push_str(raw);
            }
        } else if (raw.starts_with(' ') || raw.starts_with('\t')) && !lines.is_empty() {
            if let Some(last) = lines.last_mut() {
                last.push_str(&raw[1..]);
            }
        } else {
            lines.push(raw.to_string());
        }
        soft = lines.last().is_some_and(|l| l.ends_with('=') && l.to_ascii_uppercase().contains("QUOTED-PRINTABLE"));
        if soft {
            if let Some(last) = lines.last_mut() {
                last.pop();
            }
        }
    }
    lines
}

/// A property value with its quoted-printable encoding undone, when the parameters say it is used.
fn decode(value: &str, params: &[String]) -> String {
    if !params.iter().any(|p| p.contains("QUOTED-PRINTABLE")) {
        return value.to_string();
    }
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'=' && i + 2 < bytes.len() {
            if let Some(b) = std::str::from_utf8(&bytes[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `text` cut at each `sep` that is not escaped with a backslash.
fn split_unescaped(text: &str, sep: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut escaped = false;
    for (i, c) in text.char_indices() {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == sep {
            parts.push(&text[start..i]);
            start = i + c.len_utf8();
        }
    }
    parts.push(&text[start..]);
    parts
}

/// A vCard text value with its backslash escapes undone.
fn unescape(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    let mut chars = v.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n' | 'N') => out.push('\n'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out.trim().to_string()
}

/// A value as vCard text: backslashes, commas, semicolons and line breaks escaped.
fn escape(v: &str) -> String {
    v.replace('\\', "\\\\").replace(';', "\\;").replace(',', "\\,").replace("\r\n", "\\n").replace('\n', "\\n")
}

/// A CSV field, quoted when it needs to be.
fn quote(v: &str) -> String {
    if v.contains([',', '"', '\n', '\r']) { format!("\"{}\"", v.replace('"', "\"\"")) } else { v.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Ada Lovelace\r\nN:Lovelace;Ada;;;\r\nORG:Analytical Engines\\, Ltd;Research\r\nTITLE:Countess\r\nEMAIL;TYPE=INTERNET:ada@example.com\r\nEMAIL:ada@work.example\r\nTEL;TYPE=CELL:+44 20 7946 0000\r\nADR;TYPE=HOME:;;12 St James's Sq;London;;SW1;UK\r\nURL:https://example.com/ada\r\nNOTE:First line\\nSecond; line\r\n  with a fold\r\nEND:VCARD\r\nBEGIN:VCARD\r\nVERSION:2.1\r\nN:Babbage;Charles\r\nTEL;WORK:123\r\nEND:VCARD\r\n";

    #[test]
    fn contacts_are_read_with_their_fields() {
        let c = parse(SAMPLE);
        assert_eq!(c.len(), 2);
        assert_eq!(c[0][0], "Ada Lovelace");
        assert_eq!((c[0][1].as_str(), c[0][2].as_str()), ("Ada", "Lovelace"));
        assert_eq!(c[0][3], "Analytical Engines, Ltd");
        assert_eq!((c[0][5].as_str(), c[0][6].as_str()), ("ada@example.com", "ada@work.example"));
        assert_eq!(c[0][7], "+44 20 7946 0000");
        assert_eq!((c[0][10].as_str(), c[0][11].as_str(), c[0][14].as_str()), ("12 St James's Sq", "London", "UK"));
        assert_eq!(c[0][17], "First line\nSecond; line with a fold");
        // A contact without FN gets its name from N.
        assert_eq!(c[1][0], "Charles Babbage");
        assert_eq!(c[1][7], "123");
    }

    #[test]
    fn the_csv_has_a_header_and_quotes_what_needs_it() {
        let csv = to_csv(SAMPLE);
        let mut lines = csv.lines();
        assert!(lines.next().is_some_and(|h| h.starts_with("Full Name,First Name,Last Name")));
        assert!(csv.contains("\"Analytical Engines, Ltd\""));
    }

    #[test]
    fn quoted_printable_values_are_decoded() {
        let t = "BEGIN:VCARD\r\nVERSION:2.1\r\nFN;ENCODING=QUOTED-PRINTABLE:Jos=C3=A9 =\r\nGarcia\r\nEND:VCARD\r\n";
        assert_eq!(parse(t)[0][0], "José Garcia");
    }

    #[test]
    fn text_that_is_not_a_vcard_has_no_contacts() {
        assert!(parse("hello\nworld").is_empty());
    }

    #[test]
    fn escaping_round_trips() {
        assert_eq!(unescape(&escape("a, b; c\\d\ne")), "a, b; c\\d\ne");
    }
}
