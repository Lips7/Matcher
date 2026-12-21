//! Python bindings for the matcher engine.
use std::collections::HashMap;

use matcher_rs::{Matcher, MatcherBuilder, Transform};
use pyo3::{
    Bound,
    exceptions::{PyTypeError, PyValueError},
    prelude::{Py, PyAny, PyModule, PyResult, Python, pyclass, pymethods, pymodule},
    pybacked::PyBackedStr,
    types::{PyAnyMethods, PyBytes, PyDict, PyDictMethods, PyModuleMethods, PyType},
};

fn extract_transform(obj: &Bound<'_, PyAny>) -> PyResult<Transform> {
    if let Ok(bits) = obj.extract::<u8>() {
        Ok(Transform::from_bits_retain(bits))
    } else if let Ok(value) = obj.extract::<PyTransform>() {
        Ok(value.0)
    } else {
        Err(PyTypeError::new_err("transform must be Transform or int"))
    }
}

/// Bitflag enum controlling which text normalizations to apply before matching.
///
/// Compose flags with the `|` operator: `Transform.DELETE |
/// Transform.NORMALIZE`. Usable as dict keys in the JSON table passed to
/// `Matcher`.
#[pyclass(name = "Transform", module = "matcher_py", eq, from_py_object)]
#[derive(Clone, PartialEq, Eq)]
pub struct PyTransform(Transform);

#[pymethods]
impl PyTransform {
    /// No transformation — match against raw text.
    #[classattr]
    const NONE: u8 = Transform::None.bits();

    /// CJK variant normalization (Traditional → Simplified, Kyūjitai →
    /// Shinjitai).
    #[classattr]
    const VARIANT_NORM: u8 = Transform::VariantNorm.bits();

    /// Remove configured noise codepoints (punctuation, symbols).
    #[classattr]
    const DELETE: u8 = Transform::Delete.bits();

    /// Fullwidth → halfwidth, uppercase → lowercase normalization.
    #[classattr]
    const NORMALIZE: u8 = Transform::Normalize.bits();

    /// Shorthand for `DELETE | NORMALIZE`.
    #[classattr]
    const DELETE_NORMALIZE: u8 = Transform::DeleteNormalize.bits();

    /// Shorthand for `VARIANT_NORM | DELETE | NORMALIZE`.
    #[classattr]
    const VARIANT_NORM_DELETE_NORMALIZE: u8 = Transform::VariantNormDeleteNormalize.bits();

    /// CJK → Latin romanization (word-level pinyin/romaji/revised
    /// romanization).
    #[classattr]
    const ROMANIZE: u8 = Transform::Romanize.bits();

    /// CJK → Latin romanization (character-level, no inter-syllable spaces).
    #[classattr]
    const ROMANIZE_CHAR: u8 = Transform::RomanizeChar.bits();

    /// Emoji → English word normalization via CLDR short names.
    #[classattr]
    const EMOJI_NORM: u8 = Transform::EmojiNorm.bits();

    /// Construct a `Transform` from raw `u8` bits.
    #[new]
    fn new(bits: u8) -> Self {
        PyTransform(Transform::from_bits_retain(bits))
    }

    /// Combine two transforms: `Transform.DELETE | Transform.NORMALIZE`.
    fn __or__(&self, other: &Self) -> Self {
        PyTransform(self.0 | other.0)
    }

    /// Intersect two transforms.
    fn __and__(&self, other: &Self) -> Self {
        PyTransform(self.0 & other.0)
    }

    /// Bitwise complement.
    fn __invert__(&self) -> Self {
        PyTransform(!self.0)
    }

    /// Return the raw `u8` value.
    fn __int__(&self) -> u8 {
        self.0.bits()
    }

    /// Support `int()` conversion and sequence indexing.
    fn __index__(&self) -> u8 {
        self.0.bits()
    }

    fn __hash__(&self) -> isize {
        self.0.bits() as isize
    }

    /// Debug string showing the active flags.
    fn __repr__(&self) -> String {
        format!("{:?}", self.0)
    }
}

/// A matching rule's half-open UTF-8 byte range in the original text.
#[pyclass(name = "Match", module = "matcher_py", frozen)]
pub struct PyMatch {
    #[pyo3(get)]
    id: u32,
    #[pyo3(get)]
    start: usize,
    #[pyo3(get)]
    end: usize,
}

impl From<matcher_rs::Match> for PyMatch {
    fn from(hit: matcher_rs::Match) -> Self {
        Self {
            id: hit.id,
            start: hit.start,
            end: hit.end,
        }
    }
}

/// A rule's original expression and transformation.
#[pyclass(name = "Rule", module = "matcher_py", frozen)]
pub struct PyRule {
    #[pyo3(get)]
    id: u32,
    #[pyo3(get)]
    expression: String,
    #[pyo3(get)]
    transform: PyTransform,
}

/// Accumulate rules and compile them into a matcher.
#[pyclass(name = "MatcherBuilder", module = "matcher_py")]
pub struct PyMatcherBuilder {
    rules: Vec<(u32, u8, String)>,
}

#[pymethods]
impl PyMatcherBuilder {
    #[new]
    fn new() -> Self {
        Self { rules: Vec::new() }
    }

    fn add_rule(
        &mut self,
        id: u32,
        transform: &Bound<'_, PyAny>,
        expression: &str,
    ) -> PyResult<()> {
        self.rules.push((
            id,
            extract_transform(transform)?.bits(),
            expression.to_owned(),
        ));
        Ok(())
    }

    /// Compile and drain the builder.
    fn build(&mut self) -> PyResult<PyMatcher> {
        build_from_rules(std::mem::take(&mut self.rules))
    }
}

fn build_from_rules(rules: Vec<(u32, u8, String)>) -> PyResult<PyMatcher> {
    let mut builder = MatcherBuilder::new();
    for (id, bits, expression) in &rules {
        builder = builder.add_rule(*id, Transform::from_bits_retain(*bits), expression);
    }
    let matcher = builder
        .build()
        .map_err(|e| PyValueError::new_err(e.to_string()))?;
    Ok(PyMatcher { matcher, rules })
}

/// Immutable matcher. Query methods release the GIL.
#[pyclass(name = "Matcher", module = "matcher_py")]
pub struct PyMatcher {
    matcher: Matcher,
    rules: Vec<(u32, u8, String)>,
}

#[pymethods]
impl PyMatcher {
    /// Construct from a JSON table of transform bits to rule IDs to
    /// expressions.
    #[new]
    fn new(table_bytes: &[u8]) -> PyResult<Self> {
        let table: matcher_rs::RuleTableSerde<'_> = sonic_rs::from_slice(table_bytes)
            .map_err(|e| PyValueError::new_err(format!("Invalid rule table: {e}")))?;
        let rules = table
            .iter()
            .flat_map(|(transform, inner)| {
                inner
                    .iter()
                    .map(move |(&id, expression)| (id, transform.bits(), expression.to_string()))
            })
            .collect();
        let matcher = Matcher::new(&table).map_err(|e| PyValueError::new_err(e.to_string()))?;
        Ok(Self { matcher, rules })
    }

    /// Construct directly from a nested dict.
    #[classmethod]
    fn from_dict(_cls: &Bound<'_, PyType>, table: &Bound<'_, PyDict>) -> PyResult<Self> {
        let mut rules = Vec::new();
        for (transform, inner) in table.iter() {
            let bits = extract_transform(&transform)?.bits();
            let inner: &Bound<'_, PyDict> = inner
                .cast()
                .map_err(|_| PyTypeError::new_err("table values must be dict[int, str]"))?;
            for (id, expression) in inner.iter() {
                rules.push((id.extract::<u32>()?, bits, expression.extract::<String>()?));
            }
        }
        build_from_rules(rules)
    }

    fn __getnewargs__(&self, py: Python<'_>) -> PyResult<(Py<PyBytes>,)> {
        let mut table: HashMap<u8, HashMap<u32, &str>> = HashMap::new();
        for (id, bits, expression) in &self.rules {
            table.entry(*bits).or_default().insert(*id, expression);
        }
        let bytes = sonic_rs::to_vec(&table).map_err(|e| PyValueError::new_err(e.to_string()))?;
        Ok((PyBytes::new(py, &bytes).into(),))
    }

    fn __reduce__(&self, py: Python<'_>) -> PyResult<(Py<PyType>, (Py<PyBytes>,))> {
        Ok((
            py.get_type::<PyMatcher>().unbind(),
            self.__getnewargs__(py)?,
        ))
    }

    fn __repr__(&self) -> String {
        format!("Matcher(rules={})", self.rules.len())
    }

    fn rule(&self, id: u32) -> Option<PyRule> {
        self.matcher.rule(id).map(|rule| PyRule {
            id: rule.id,
            expression: rule.expression.to_owned(),
            transform: PyTransform(rule.transform),
        })
    }

    /// Summarize the compiled rule count and transformation flags.
    fn stats<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let stats = PyDict::new(py);
        stats.set_item("rule_count", self.rules.len())?;
        let mut transforms: Vec<u32> = self
            .rules
            .iter()
            .map(|(_, bits, _)| u32::from(*bits))
            .collect();
        transforms.sort_unstable();
        transforms.dedup();
        stats.set_item("transforms", transforms)?;
        Ok(stats)
    }

    fn heap_bytes(&self) -> usize {
        self.matcher.heap_bytes()
    }

    fn is_match(&self, py: Python<'_>, text: &str) -> bool {
        py.detach(|| self.matcher.is_match(text))
    }

    fn find_any(&self, py: Python<'_>, text: &str) -> Option<u32> {
        py.detach(|| self.matcher.find_any(text))
    }

    fn match_ids(&self, py: Python<'_>, text: &str) -> Vec<u32> {
        py.detach(|| self.matcher.match_ids(text))
    }

    fn find(&self, py: Python<'_>, text: &str) -> Option<PyMatch> {
        py.detach(|| self.matcher.find(text)).map(Into::into)
    }

    fn find_all(&self, py: Python<'_>, text: &str) -> Vec<PyMatch> {
        py.detach(|| self.matcher.find_all(text))
            .into_iter()
            .map(Into::into)
            .collect()
    }

    fn batch_is_match(&self, py: Python<'_>, texts: Vec<PyBackedStr>) -> Vec<bool> {
        py.detach(|| {
            let refs: Vec<&str> = texts.iter().map(|s| &**s).collect();
            self.matcher.batch_is_match(&refs)
        })
    }

    fn batch_find_any(&self, py: Python<'_>, texts: Vec<PyBackedStr>) -> Vec<Option<u32>> {
        py.detach(|| {
            let refs: Vec<&str> = texts.iter().map(|s| &**s).collect();
            self.matcher.batch_find_any(&refs)
        })
    }

    fn batch_match_ids(&self, py: Python<'_>, texts: Vec<PyBackedStr>) -> Vec<Vec<u32>> {
        py.detach(|| {
            let refs: Vec<&str> = texts.iter().map(|s| &**s).collect();
            self.matcher.batch_match_ids(&refs)
        })
    }

    fn batch_find(&self, py: Python<'_>, texts: Vec<PyBackedStr>) -> Vec<Option<PyMatch>> {
        py.detach(|| {
            let refs: Vec<&str> = texts.iter().map(|s| &**s).collect();
            self.matcher.batch_find(&refs)
        })
        .into_iter()
        .map(|hit| hit.map(Into::into))
        .collect()
    }

    fn batch_find_all(&self, py: Python<'_>, texts: Vec<PyBackedStr>) -> Vec<Vec<PyMatch>> {
        py.detach(|| {
            let refs: Vec<&str> = texts.iter().map(|s| &**s).collect();
            self.matcher.batch_find_all(&refs)
        })
        .into_iter()
        .map(|row| row.into_iter().map(Into::into).collect())
        .collect()
    }
}

#[pymodule]
fn matcher_py(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyTransform>()?;
    m.add_class::<PyMatcher>()?;
    m.add_class::<PyMatcherBuilder>()?;
    m.add_class::<PyMatch>()?;
    m.add_class::<PyRule>()?;
    Ok(())
}
