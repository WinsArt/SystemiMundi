//! Data packs: data that lives outside the code (docs/data.md).
//!
//! A data pack is a folder `data/<id>/` with
//! - `pack.toml`: where the data comes from, when it was retrieved and under which licence,
//! - `LICENSE`: the licence text or a reference to it,
//! - data files (`*.csv`, `*.toml`).
//!
//! Every run has a licence profile. In the `commercial` profile, packs that are not marked
//! `commercial = true` (e.g. NonCommercial licences) are refused with an error – never skipped
//! silently. Every pack a run uses is listed in its output with attribution.
//!
//! Loading from disk ([`Catalog::load_dir`]) is only used natively; the browser will pass the
//! file texts directly ([`DataPack::from_texts`]).

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};

use serde::{Deserialize, Serialize};

use crate::error::EngineError;

/// Which data a run may use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Profile {
    /// All packs, including NonCommercial ones: school, research, the free web page.
    #[default]
    Open,
    /// Only packs with `commercial = true`: any commercial product, e.g. a game that is sold.
    Commercial,
}

/// Contents of `pack.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackMeta {
    pub id: String,
    pub title: String,
    /// Where the data comes from (web address or publication).
    pub source: String,
    /// Date the data was retrieved, `YYYY-MM-DD`.
    pub retrieved: String,
    /// SPDX licence identifier, e.g. `CC-BY-4.0`, `CC-BY-3.0-IGO`.
    pub license: String,
    /// May the data be used commercially? `false` for NonCommercial licences.
    pub commercial: bool,
    /// Must derived data be shared under the same licence (SA, ODbL)?
    pub share_alike: bool,
    /// Text to show wherever results based on this pack appear.
    pub attribution: String,
    /// Anything a user of the data should know (coverage, known gaps, processing steps).
    #[serde(default)]
    pub notes: String,
}

/// One data pack with the texts of its files.
///
/// A CSV file is parsed the first time it is asked for and then kept (`parsed`), so a module that
/// reads ten series from one large file parses it once, not ten times. Series are kept the same
/// way (`series_kept`), so the next run on the same catalog reads none of them again. What is kept
/// is exactly what reading gives, so results do not depend on whether something was read before.
#[derive(Debug, Clone)]
pub struct DataPack {
    pub meta: PackMeta,
    /// File name -> file content, in name order.
    pub files: BTreeMap<String, String>,
    /// File name -> the parsed table (or the parse error), filled on first use.
    parsed: BTreeMap<String, OnceLock<Result<Arc<Table>, String>>>,
    /// Series name -> the series, filled on first successful use. Errors are not kept.
    series_kept: Arc<Mutex<BTreeMap<String, Arc<Series>>>>,
}

impl DataPack {
    /// Builds a pack from the text of `pack.toml` and its other files (name -> text).
    /// `files` must contain `LICENSE`.
    pub fn from_texts(pack_toml: &str, files: BTreeMap<String, String>) -> Result<DataPack, EngineError> {
        let meta: PackMeta = toml::from_str(pack_toml).map_err(|e| data_error(format!("pack.toml: {e}")))?;
        let at = |m: &str| data_error(format!("pack '{}': {m}", meta.id));
        if meta.id.is_empty() || !meta.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
            return Err(at("id must use only a-z, 0-9 and _"));
        }
        for (name, value) in [
            ("title", &meta.title),
            ("source", &meta.source),
            ("license", &meta.license),
            ("attribution", &meta.attribution),
        ] {
            if value.trim().is_empty() {
                return Err(at(&format!("`{name}` must not be empty")));
            }
        }
        if !is_date(&meta.retrieved) {
            return Err(at("`retrieved` must be a date YYYY-MM-DD"));
        }
        if !files.contains_key("LICENSE") {
            return Err(at("a LICENSE file is required (licence text or reference)"));
        }
        let parsed = files.keys().map(|name| (name.clone(), OnceLock::new())).collect();
        Ok(DataPack { meta, files, parsed, series_kept: Arc::default() })
    }

    /// Text of a file of this pack.
    pub fn file(&self, name: &str) -> Result<&str, EngineError> {
        self.files
            .get(name)
            .map(String::as_str)
            .ok_or_else(|| data_error(format!("pack '{}' has no file '{name}'", self.meta.id)))
    }

    /// A CSV file of this pack as a table. Parsed on the first call, shared after that.
    pub fn table(&self, name: &str) -> Result<Arc<Table>, EngineError> {
        let text = self.file(name)?;
        let slot =
            self.parsed.get(name).ok_or_else(|| data_error(format!("pack '{}' has no file '{name}'", self.meta.id)))?;
        slot.get_or_init(|| Table::parse(text).map(Arc::new))
            .clone()
            .map_err(|e| data_error(format!("pack '{}', {name}: {e}", self.meta.id)))
    }

    /// A time series of this pack, described in `series.toml`:
    ///
    /// ```toml
    /// [population]
    /// file = "population.csv"     # columns region, year, value
    /// unit = "people"             # from the fixed unit list
    /// description = "Total population on 31 Dec"
    /// ```
    ///
    /// Several series may share one file: `column = "deaths_0_14"` names the value column
    /// (default `value`). This keeps large packs small (region and year are written once).
    /// An empty value means "no value for this region and year" (e.g. a year with a stock but no
    /// flows); asking for it is an error, as for a missing row.
    pub fn series(&self, name: &str) -> Result<Arc<Series>, EngineError> {
        // A poisoned lock (a panic while holding it) only loses the kept series; read them again.
        let kept =
            |lock: &Mutex<BTreeMap<String, Arc<Series>>>| lock.lock().map(|m| m.get(name).cloned()).ok().flatten();
        if let Some(series) = kept(&self.series_kept) {
            return Ok(series);
        }
        let series = Arc::new(self.read_series(name)?);
        if let Ok(mut map) = self.series_kept.lock() {
            map.insert(name.to_string(), Arc::clone(&series));
        }
        Ok(series)
    }

    /// Whether `series.toml` of this pack lists the series `name`.
    pub fn has_series(&self, name: &str) -> Result<bool, EngineError> {
        let all: BTreeMap<String, SeriesMeta> = toml::from_str(self.file("series.toml")?)
            .map_err(|e| data_error(format!("pack '{}', series.toml: {e}", self.meta.id)))?;
        Ok(all.contains_key(name))
    }

    /// Reads one series from its file (see [`DataPack::series`]).
    fn read_series(&self, name: &str) -> Result<Series, EngineError> {
        let at = |m: String| data_error(format!("pack '{}', series '{name}': {m}", self.meta.id));
        let all: BTreeMap<String, SeriesMeta> =
            toml::from_str(self.file("series.toml")?).map_err(|e| at(format!("series.toml: {e}")))?;
        let meta = all
            .get(name)
            .cloned()
            .ok_or_else(|| at(format!("not in series.toml (available: {:?})", all.keys().collect::<Vec<_>>())))?;
        crate::units::check(&meta.unit, &format!("series '{name}' of pack '{}'", self.meta.id))?;
        let table = self.table(&meta.file)?;
        let value_column = meta.column.as_deref().unwrap_or("value");
        let columns = ["region", "year", value_column].map(|c| table.column(c));
        let [Ok(region), Ok(year), Ok(value)] = columns else {
            return Err(at(format!("{} needs the columns region, year, {value_column}", meta.file)));
        };
        let mut values = BTreeMap::new();
        for (i, row) in table.rows.iter().enumerate() {
            let line = i + 2;
            let y: i32 = row[year].parse().map_err(|_| at(format!("{}, line {line}: bad year", meta.file)))?;
            if row[value].is_empty() {
                continue;
            }
            // `str::parse` rounds correctly and the same way on every platform.
            let v: f64 = row[value].parse().map_err(|_| at(format!("{}, line {line}: bad value", meta.file)))?;
            if !v.is_finite() {
                return Err(at(format!("{}, line {line}: value must be finite", meta.file)));
            }
            if values.insert((row[region].clone(), y), v).is_some() {
                return Err(at(format!("{}, line {line}: region and year given twice", meta.file)));
            }
        }
        Ok(Series { unit: meta.unit, description: meta.description, values })
    }
}

/// One entry of `series.toml`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct SeriesMeta {
    file: String,
    /// Value column; `value` if not given.
    #[serde(default)]
    column: Option<String>,
    unit: String,
    description: String,
}

/// A time series per region from a data pack.
#[derive(Debug, Clone, PartialEq)]
pub struct Series {
    pub unit: String,
    pub description: String,
    /// (region, year) -> value.
    pub values: BTreeMap<(String, i32), f64>,
}

impl Series {
    /// Value for one region and year; an error if the pack has none (never filled in or guessed).
    pub fn get(&self, region: &str, year: i32) -> Result<f64, EngineError> {
        self.values
            .get(&(region.to_string(), year))
            .copied()
            .ok_or_else(|| data_error(format!("no value for region '{region}' in {year}")))
    }
}

fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

fn data_error(message: String) -> EngineError {
    EngineError::Data(message)
}

/// All data packs available to a run, by id.
///
/// The packs are shared (`Arc`): cloning a catalog, as every run does, copies no file texts.
#[derive(Debug, Clone, Default)]
pub struct Catalog {
    packs: BTreeMap<String, Arc<DataPack>>,
}

impl Catalog {
    pub fn new() -> Self {
        Catalog::default()
    }

    pub fn add(&mut self, pack: DataPack) -> Result<(), EngineError> {
        let id = pack.meta.id.clone();
        if self.packs.contains_key(&id) {
            return Err(data_error(format!("pack '{id}' added twice")));
        }
        self.packs.insert(id, Arc::new(pack));
        Ok(())
    }

    /// Adds all packs of `other` (the web page loads the packs of a topic when it is opened).
    /// A pack id that is already here is an error, as in [`Catalog::add`]; nothing is added then.
    pub fn merge(&mut self, other: Catalog) -> Result<(), EngineError> {
        if let Some(id) = other.packs.keys().find(|id| self.packs.contains_key(*id)) {
            return Err(data_error(format!("pack '{id}' added twice")));
        }
        self.packs.extend(other.packs);
        Ok(())
    }

    /// Builds a catalog from file texts: pack id (folder name) -> file name -> text, each pack with
    /// its `pack.toml`. The command line reads these texts from disk ([`Catalog::load_dir`]), the
    /// web page has them built in; both then go through exactly this function.
    pub fn from_texts(folders: BTreeMap<String, BTreeMap<String, String>>) -> Result<Catalog, EngineError> {
        let mut catalog = Catalog::new();
        for (folder_name, mut files) in folders {
            let pack_toml = files
                .remove("pack.toml")
                .ok_or_else(|| data_error(format!("folder '{folder_name}' has no pack.toml")))?;
            let pack = DataPack::from_texts(&pack_toml, files)?;
            if pack.meta.id != folder_name {
                return Err(data_error(format!(
                    "folder '{folder_name}' holds pack '{}'; names must match",
                    pack.meta.id
                )));
            }
            catalog.add(pack)?;
        }
        Ok(catalog)
    }

    /// Reads every folder of `dir` that contains a `pack.toml`: `pack.toml`, `LICENSE` and all
    /// `*.csv`, `*.toml` and `*.md` files. Folder name and pack id must match.
    /// A missing `dir` gives an empty catalog.
    pub fn load_dir(dir: &Path) -> Result<Catalog, EngineError> {
        Catalog::from_texts(read_dir_texts(dir)?)
    }

    /// All packs in id order.
    pub fn packs(&self) -> impl Iterator<Item = &DataPack> {
        self.packs.values().map(|pack| pack.as_ref())
    }

    /// A pack that may be used under `profile`. NonCommercial packs are refused in the
    /// `commercial` profile with an error.
    pub fn get(&self, id: &str, profile: Profile) -> Result<&DataPack, EngineError> {
        let pack = self.packs.get(id).ok_or_else(|| {
            let known: Vec<&str> = self.packs.keys().map(String::as_str).collect();
            data_error(format!("no data pack '{id}' (available: {known:?})"))
        })?;
        if profile == Profile::Commercial && !pack.meta.commercial {
            return Err(data_error(format!(
                "pack '{id}' ({}) may not be used commercially; it is refused in the `commercial` profile",
                pack.meta.license
            )));
        }
        Ok(pack.as_ref())
    }

    /// Region ids of the region set `id`: the column `id` of `regions.csv` in pack `id`, in file order.
    pub fn region_set(&self, id: &str, profile: Profile) -> Result<Vec<String>, EngineError> {
        let table = self.get(id, profile)?.table("regions.csv")?;
        let column = table.column("id").map_err(|e| data_error(format!("pack '{id}', regions.csv: {e}")))?;
        Ok(table.rows.iter().map(|row| row[column].clone()).collect())
    }
}

/// File texts of all pack folders in `dir` (see [`Catalog::load_dir`]), in name order – never in the
/// order the operating system lists them.
pub fn read_dir_texts(dir: &Path) -> Result<BTreeMap<String, BTreeMap<String, String>>, EngineError> {
    let mut folders = BTreeMap::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(folders);
    };
    let read = |p: &Path| std::fs::read_to_string(p).map_err(|e| data_error(format!("{}: {e}", p.display())));
    for folder in entries.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.join("pack.toml").is_file()) {
        let mut files = BTreeMap::new();
        for entry in std::fs::read_dir(&folder).map_err(|e| data_error(format!("{}: {e}", folder.display())))? {
            let path = entry.map_err(|e| data_error(e.to_string()))?.path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
            let wanted =
                name == "LICENSE" || name.ends_with(".csv") || name.ends_with(".toml") || name.ends_with(".md");
            if path.is_file() && wanted {
                files.insert(name, read(&path)?);
            }
        }
        let folder_name = folder.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
        folders.insert(folder_name, files);
    }
    Ok(folders)
}

/// A CSV file: header and rows of text fields. Every row has as many fields as the header.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Table {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads CSV text (comma separated, fields may be quoted with `"`, `""` inside quotes is one `"`).
    /// Empty lines are skipped. Line ends `\n` or `\r\n`.
    pub fn parse(text: &str) -> Result<Table, String> {
        let mut lines: Vec<Vec<String>> = Vec::new();
        let mut field = String::new();
        let mut row: Vec<String> = Vec::new();
        let mut quoted = false;
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            if quoted {
                match c {
                    '"' if chars.peek() == Some(&'"') => {
                        field.push('"');
                        chars.next();
                    }
                    '"' => quoted = false,
                    _ => field.push(c),
                }
                continue;
            }
            match c {
                '"' if field.is_empty() => quoted = true,
                ',' => row.push(std::mem::take(&mut field)),
                '\r' => {}
                '\n' => {
                    row.push(std::mem::take(&mut field));
                    if !(row.len() == 1 && row[0].is_empty()) {
                        lines.push(std::mem::take(&mut row));
                    }
                    row.clear();
                }
                _ => field.push(c),
            }
        }
        if quoted {
            return Err("a quoted field is not closed".into());
        }
        if !field.is_empty() || !row.is_empty() {
            row.push(field);
            lines.push(row);
        }
        let mut lines = lines.into_iter();
        let header = lines.next().ok_or("the file is empty")?;
        let rows: Vec<Vec<String>> = lines.collect();
        for (i, r) in rows.iter().enumerate() {
            if r.len() != header.len() {
                return Err(format!("row {} has {} fields, the header has {}", i + 2, r.len(), header.len()));
            }
        }
        Ok(Table { header, rows })
    }

    /// Position of the column `name`.
    pub fn column(&self, name: &str) -> Result<usize, String> {
        self.header
            .iter()
            .position(|h| h == name)
            .ok_or_else(|| format!("no column '{name}' (columns: {:?})", self.header))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack(id: &str, commercial: bool) -> DataPack {
        let toml = format!(
            "id = '{id}'\ntitle = 'Test'\nsource = 'invented'\nretrieved = '2026-12-04'\nlicense = 'CC-BY-4.0'\n\
             commercial = {commercial}\nshare_alike = false\nattribution = 'Test'\n"
        );
        let mut files = BTreeMap::new();
        files.insert("LICENSE".to_string(), "CC-BY-4.0".to_string());
        files.insert("regions.csv".to_string(), "id,name\nFRA,France\nDEU,\"Germany, Federal Republic\"\n".to_string());
        DataPack::from_texts(&toml, files).unwrap()
    }

    #[test]
    fn csv_with_quotes_and_crlf() {
        let t = Table::parse("a,b\r\n1,\"x, \"\"y\"\"\"\r\n\r\n2,\n").unwrap();
        assert_eq!(t.header, vec!["a", "b"]);
        assert_eq!(t.rows, vec![vec!["1".to_string(), "x, \"y\"".to_string()], vec!["2".to_string(), String::new()]]);
        assert!(Table::parse("a,b\n1\n").is_err());
        assert!(Table::parse("a\n\"open\n").is_err());
        assert!(Table::parse("").is_err());
    }

    #[test]
    fn profiles_refuse_noncommercial_packs() {
        let mut catalog = Catalog::new();
        catalog.add(pack("free", true)).unwrap();
        catalog.add(pack("nc", false)).unwrap();
        assert!(catalog.get("nc", Profile::Open).is_ok());
        assert!(catalog.get("nc", Profile::Commercial).is_err());
        assert!(catalog.get("free", Profile::Commercial).is_ok());
        assert!(catalog.get("missing", Profile::Open).is_err());
        assert!(catalog.add(pack("free", true)).is_err());
        // Region sets keep the order of the file.
        assert_eq!(catalog.region_set("free", Profile::Open).unwrap(), vec!["FRA", "DEU"]);
    }

    #[test]
    fn several_series_share_one_file() {
        let ok = "id='a'
title='t'
source='s'
retrieved='2026-12-04'
license='CC0-1.0'
commercial=true
share_alike=false
attribution='x'
";
        let files = BTreeMap::from([
            ("LICENSE".to_string(), "CC0-1.0".to_string()),
            (
                "ages.csv".to_string(),
                "region,year,young,old
FRA,2000,10,2.5
FRA,2001,11,3
FRA,2002,12,
"
                .to_string(),
            ),
            (
                "series.toml".to_string(),
                "[young]
file='ages.csv'
column='young'
unit='people'
description='y'
                 [old]
file='ages.csv'
column='old'
unit='people'
description='o'
                 [missing]
file='ages.csv'
unit='people'
description='no value column'
"
                .to_string(),
            ),
        ]);
        let pack = DataPack::from_texts(ok, files).unwrap();
        assert_eq!(pack.series("young").unwrap().get("FRA", 2001).unwrap(), 11.0);
        assert_eq!(pack.series("old").unwrap().get("FRA", 2000).unwrap(), 2.5);
        assert!(pack.series("old").unwrap().get("FRA", 2002).is_err()); // empty = no value
        assert_eq!(pack.series("young").unwrap().get("FRA", 2002).unwrap(), 12.0);
        assert!(pack.series("missing").is_err()); // no column `value`
    }

    #[test]
    fn pack_metadata_is_checked() {
        let ok = "id='a'\ntitle='t'\nsource='s'\nretrieved='2026-12-04'\nlicense='CC0-1.0'\ncommercial=true\nshare_alike=false\nattribution='x'\n";
        let license = || BTreeMap::from([("LICENSE".to_string(), "CC0-1.0".to_string())]);
        assert!(DataPack::from_texts(ok, license()).is_ok());
        assert!(DataPack::from_texts(ok, BTreeMap::new()).is_err(), "LICENSE missing");
        assert!(DataPack::from_texts(&ok.replace("2026-12-04", "4.12.2026"), license()).is_err());
        assert!(DataPack::from_texts(&ok.replace("id='a'", "id='A b'"), license()).is_err());
        assert!(DataPack::from_texts(&ok.replace("source='s'", "source=' '"), license()).is_err());
        assert!(DataPack::from_texts(&format!("{ok}typo=1\n"), license()).is_err());
    }

    #[test]
    fn tables_and_series_are_read_once_and_shared() {
        let mut files = BTreeMap::new();
        files.insert("LICENSE".to_string(), "CC-BY-4.0".to_string());
        files.insert(
            "series.toml".to_string(),
            "[pop]
file = 'pop.csv'
unit = 'people'
description = 'P'

[bad]
file = 'bad.csv'
unit = 'people'
description = 'B'
"
            .to_string(),
        );
        files.insert(
            "pop.csv".to_string(),
            "region,year,value
FRA,2000,5
"
            .to_string(),
        );
        files.insert(
            "bad.csv".to_string(),
            "region,year,value
FRA,2000,x
"
            .to_string(),
        );
        let toml = "id='a'
title='t'
source='s'
retrieved='2026-12-05'
license='CC-BY-4.0'
commercial=true
share_alike=false
attribution='a'
";
        let mut catalog = Catalog::new();
        catalog.add(DataPack::from_texts(toml, files).unwrap()).unwrap();
        let pack = catalog.get("a", Profile::Open).unwrap();
        let first = pack.series("pop").unwrap();
        assert_eq!(first.get("FRA", 2000).unwrap(), 5.0);
        // The second call, also through a clone of the catalog, gets the very same series.
        let copy = catalog.clone();
        assert!(Arc::ptr_eq(&first, &copy.get("a", Profile::Open).unwrap().series("pop").unwrap()));
        assert!(Arc::ptr_eq(&pack.table("pop.csv").unwrap(), &pack.table("pop.csv").unwrap()));
        // Errors are given every time, never kept as a value.
        assert!(pack.series("bad").is_err());
        assert!(pack.series("bad").is_err());
        assert!(pack.series("missing").is_err());
    }
}
