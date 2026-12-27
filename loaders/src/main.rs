//! Streaming FASTA and VCF loaders.
//!
//! Designed for large tumor and whole-genome files. Yields records
//! incrementally so memory stays bounded.

use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

/// A single FASTA record (header + sequence).
#[derive(Debug, Clone)]
pub struct FastaRecord {
    pub id: String,
    pub description: String,
    pub sequence: String,
}

/// Streaming FASTA reader.
pub struct FastaReader<R: BufRead> {
    reader: R,
    current_header: Option<String>,
    current_seq: String,
}

impl<R: BufRead> FastaReader<R> {
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            current_header: None,
            current_seq: String::new(),
        }
    }

    /// Open a FASTA file from a path.
    pub fn from_path<P: AsRef<Path>>(path: P) -> std::io::Result<FastaReader<BufReader<File>>> {
        let file = File::open(path)?;
        Ok(FastaReader::new(BufReader::new(file)))
    }
}

impl<R: BufRead> Iterator for FastaReader<R> {
    type Item = std::io::Result<FastaRecord>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let mut line = String::new();
            match self.reader.read_line(&mut line) {
                Ok(0) => {
                    // EOF
                    if let Some(header) = self.current_header.take() {
                        let (id, description) = split_header(&header);
                        let rec = FastaRecord {
                            id,
                            description,
                            sequence: std::mem::take(&mut self.current_seq),
                        };
                        return Some(Ok(rec));
                    }
                    return None;
                }
                Ok(_) => {
                    let line = line.trim_end();
                    if line.starts_with('>') {
                        if let Some(header) = self.current_header.take() {
                            let (id, description) = split_header(&header);
                            let rec = FastaRecord {
                                id,
                                description,
                                sequence: std::mem::take(&mut self.current_seq),
                            };
                            self.current_header = Some(line[1..].to_string());
                            return Some(Ok(rec));
                        }
                        self.current_header = Some(line[1..].to_string());
                    } else if !line.is_empty() {
                        self.current_seq.push_str(line);
                    }
                }
                Err(e) => return Some(Err(e)),
            }
        }
    }
}

fn split_header(header: &str) -> (String, String) {
    if let Some(idx) = header.find(' ') {
        (header[..idx].to_string(), header[idx + 1..].to_string())
    } else {
        (header.to_string(), String::new())
    }
}

/// A simplified VCF variant (1-based POS, REF, ALT).
#[derive(Debug, Clone)]
pub struct VcfVariant {
    pub chrom: String,
    pub pos: u64,
    pub id: String,
    pub ref_bases: String,
    pub alt_bases: String,
    pub qual: Option<f32>,
    pub filter: String,
    pub info: String,
}

/// Streaming VCF reader (skips header lines starting with #).
pub struct VcfReader<R: BufRead> {
    reader: R,
}

impl<R: BufRead> VcfReader<R> {
    pub fn new(reader: R) -> Self {
        Self { reader }
    }

    pub fn from_path<P: AsRef<Path>>(path: P) -> std::io::Result<VcfReader<BufReader<File>>> {
        let file = File::open(path)?;
        Ok(VcfReader::new(BufReader::new(file)))
    }
}

impl<R: BufRead> Iterator for VcfReader<R> {
    type Item = std::io::Result<VcfVariant>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let mut line = String::new();
            match self.reader.read_line(&mut line) {
                Ok(0) => return None,
                Ok(_) => {
                    let line = line.trim_end();
                    if line.is_empty() || line.starts_with('#') {
                        continue;
                    }
                    let fields: Vec<&str> = line.split('\t').collect();
                    if fields.len() < 8 {
                        continue;
                    }
                    let pos = fields[1].parse::<u64>().unwrap_or(0);
                    let qual = fields[5].parse::<f32>().ok();
                    let var = VcfVariant {
                        chrom: fields[0].to_string(),
                        pos,
                        id: fields[2].to_string(),
                        ref_bases: fields[3].to_string(),
                        alt_bases: fields[4].to_string(),
                        qual,
                        filter: fields[6].to_string(),
                        info: fields[7].to_string(),
                    };
                    return Some(Ok(var));
                }
                Err(e) => return Some(Err(e)),
            }
        }
    }
}

/// Example: stream a FASTA and print record counts and lengths.
fn demo_fasta() -> std::io::Result<()> {
    // In real use: FastaReader::from_path("tumor.fa")?
    println!("FASTA loader ready. Use FastaReader::from_path(...) for streaming.");
    Ok(())
}

/// Example: stream a VCF and count variants.
fn demo_vcf() -> std::io::Result<()> {
    println!("VCF loader ready. Use VcfReader::from_path(...) for streaming.");
    Ok(())
}

fn main() -> std::io::Result<()> {
    println!("Streaming FASTA / VCF loaders");
    demo_fasta()?;
    demo_vcf()?;
    println!("See README.md and DESIGN.md in this crate for usage.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn fasta_roundtrip() {
        let data = b">seq1 desc\nACGT\n>seq2\nTTTT\n";
        let reader = FastaReader::new(Cursor::new(data));
        let recs: Vec<_> = reader.collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(recs.len(), 2);
        assert_eq!(recs[0].id, "seq1");
        assert_eq!(recs[0].sequence, "ACGT");
        assert_eq!(recs[1].id, "seq2");
        assert_eq!(recs[1].sequence, "TTTT");
    }

    #[test]
    fn vcf_skips_header() {
        let data = b"##fileformat=VCFv4.2\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\nchr1\t100\t.\tA\tT\t.\tPASS\t.\n";
        let reader = VcfReader::new(Cursor::new(data));
        let vars: Vec<_> = reader.collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(vars.len(), 1);
        assert_eq!(vars[0].chrom, "chr1");
        assert_eq!(vars[0].pos, 100);
        assert_eq!(vars[0].ref_bases, "A");
        assert_eq!(vars[0].alt_bases, "T");
    }
}
