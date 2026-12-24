//! Node-API bindings shared by native and single-threaded WASI builds.

use matcher_rs::{Matcher as Core, MatcherBuilder};
use napi::{
    Env, Error, JSON, Result,
    bindgen_prelude::{Array, JsObjectValue},
};
use napi_derive::napi;

#[napi]
#[allow(non_camel_case_types)]
pub enum Transform {
    NONE = 0,
    VARIANT = 1,
    DELETE = 2,
    NORMALIZE = 4,
    DIACRITIC = 8,
    CONFUSABLE = 16,
    DIGIT = 32,
    ROMANIZE = 64,
    ROMANIZE_COMPACT = 128,
    EMOJI = 256,
}

/// Half-open UTF-8 byte offsets in the original input.
#[napi(object)]
pub struct Match {
    pub id: u32,
    pub start: f64,
    pub end: f64,
}

impl From<matcher_rs::Match> for Match {
    fn from(hit: matcher_rs::Match) -> Self {
        Self {
            id: hit.id,
            start: hit.start as f64,
            end: hit.end as f64,
        }
    }
}

#[napi(object)]
pub struct Rule {
    pub id: u32,
    pub transform: u16,
    #[napi(ts_type = "'literal' | 'expression'")]
    pub kind: String,
    pub text: String,
}

#[napi]
pub struct Matcher(Option<Core>);

impl Matcher {
    fn core(&self) -> Result<&Core> {
        self.0
            .as_ref()
            .ok_or_else(|| Error::from_reason("Matcher is closed"))
    }
}

fn hits(row: Vec<matcher_rs::Match>) -> Vec<Match> {
    row.into_iter().map(Into::into).collect()
}

fn borrowed(texts: &[String]) -> Vec<&str> {
    texts.iter().map(String::as_str).collect()
}

#[napi]
impl Matcher {
    /// Compile a JSON rule table using the shared Rust schema.
    #[napi(constructor)]
    pub fn new(json: String) -> Result<Self> {
        let builder: MatcherBuilder<'static> =
            serde_json::from_str(&json).map_err(|err| Error::from_reason(err.to_string()))?;
        // Let the allocator reuse the input buffer while building the indexes.
        drop(json);
        builder
            .build()
            .map(|core| Self(Some(core)))
            .map_err(|err| Error::from_reason(err.to_string()))
    }

    #[napi(
        factory,
        ts_args_type = "rules: ReadonlyArray<{ id: number; transform: number } & ({ literal: string; expression?: never } | { expression: string; literal?: never })>"
    )]
    pub fn from_rules(env: Env, rules: Array<'_>) -> Result<Self> {
        let json: JSON = env.get_global()?.get_named_property_unchecked("JSON")?;
        Self::new(json.stringify(rules)?)
    }

    /// Release compiled rules without waiting for garbage collection.
    #[napi]
    pub fn close(&mut self) {
        self.0 = None;
    }

    #[napi]
    pub fn serialize(&self) -> Result<String> {
        serde_json::to_string(self.core()?).map_err(|err| Error::from_reason(err.to_string()))
    }

    #[napi]
    pub fn rule(&self, id: f64) -> Result<Option<Rule>> {
        if id != f64::from(id as u32) {
            return Err(Error::from_reason("Expected a uint32 rule ID"));
        }
        Ok(self.core()?.rule(id as u32).map(|rule| Rule {
            id: rule.id,
            transform: rule.transform.bits(),
            kind: rule.kind.field_name().into(),
            text: rule.text.into(),
        }))
    }

    #[napi]
    pub fn is_match(&self, text: String) -> Result<bool> {
        Ok(self.core()?.is_match(&text))
    }

    #[napi]
    pub fn find_any(&self, text: String) -> Result<Option<u32>> {
        Ok(self.core()?.find_any(&text))
    }

    #[napi]
    pub fn match_ids(&self, text: String) -> Result<Vec<u32>> {
        Ok(self.core()?.match_ids(&text))
    }

    #[napi]
    pub fn find(&self, text: String) -> Result<Option<Match>> {
        Ok(self.core()?.find(&text).map(Into::into))
    }

    #[napi]
    pub fn find_all(&self, text: String) -> Result<Vec<Match>> {
        Ok(hits(self.core()?.find_all(&text)))
    }

    #[napi]
    pub fn batch_is_match(&self, texts: Vec<String>) -> Result<Vec<bool>> {
        Ok(self.core()?.batch_is_match(&borrowed(&texts)))
    }

    #[napi]
    pub fn batch_find_any(&self, texts: Vec<String>) -> Result<Vec<Option<u32>>> {
        Ok(self.core()?.batch_find_any(&borrowed(&texts)))
    }

    #[napi]
    pub fn batch_match_ids(&self, texts: Vec<String>) -> Result<Vec<Vec<u32>>> {
        Ok(self.core()?.batch_match_ids(&borrowed(&texts)))
    }

    #[napi]
    pub fn batch_find(&self, texts: Vec<String>) -> Result<Vec<Option<Match>>> {
        Ok(self
            .core()?
            .batch_find(&borrowed(&texts))
            .into_iter()
            .map(|hit| hit.map(Into::into))
            .collect())
    }

    #[napi]
    pub fn batch_find_all(&self, texts: Vec<String>) -> Result<Vec<Vec<Match>>> {
        Ok(self
            .core()?
            .batch_find_all(&borrowed(&texts))
            .into_iter()
            .map(hits)
            .collect())
    }
}
