use std::{
    collections::BTreeMap,
    io::{self, Write},
};
pub type Report = BTreeMap<String, String>;
pub fn row(k: &str, v: impl ToString) -> Report {
    [(k.to_owned(), v.to_string())].into()
}
pub fn render(w: &mut impl Write, r: &Report, format: &str) -> io::Result<()> {
    match format {
        "json" => {
            serde_json::to_writer(&mut *w, r)?;
            writeln!(w)
        }
        "csv" => {
            let mut out = csv::Writer::from_writer(w);
            out.write_record(r.keys())?;
            out.write_record(r.values())?;
            out.flush()
        }
        _ => {
            for (k, v) in r {
                writeln!(w, "{k:<20}  {v}")?
            }
            Ok(())
        }
    }
}
pub fn redact(s: &str) -> String {
    let c: Vec<_> = s.chars().collect();
    if c.len() < 12 {
        return "***".into();
    }
    format!(
        "{}...{}",
        c[..6].iter().collect::<String>(),
        c[c.len() - 4..].iter().collect::<String>()
    )
}
