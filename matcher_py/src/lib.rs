//! Python bindings for the matcher engine.
use matcher_rs::{Matcher, MatcherBuilder, Transform};
use pyo3::{
    Bound,
    exceptions::{PyTypeError, PyValueError},
    prelude::{Py, PyAny, PyModule, PyResult, Python, pyclass, pymethods, pymodule},
    pybacked::PyBackedStr,
    types::{PyAnyMethods, PyBytes, PyDict, PyDictMethods, PyModuleMethods, PyType},
};

fn extract_transform(obj: &Bound<'_, PyAny>) -> PyResult<Transform> {
    let bits = obj.extract::<u16>()?;
    Transform::checked(bits).map_err(|e| PyValueError::new_err(e.to_string()))
}

fn transform_object(py: Python<'_>, transform: Transform) -> PyResult<Py<PyAny>> {
    Ok(py
        .import("matcher_py")?
        .getattr("Transform")?
        .call1((transform.bits(),))?
        .unbind())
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

/// Original expression and canonical transform.
#[pyclass(name = "Rule", module = "matcher_py", frozen)]
pub struct PyRule {
    #[pyo3(get)]
    id: u32,
    #[pyo3(get)]
    expression: String,
    transform: Transform,
}

#[pymethods]
impl PyRule {
    #[getter]
    fn transform(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        transform_object(py, self.transform)
    }
}

/// Accumulate rules and compile them into a matcher.
#[pyclass(name = "MatcherBuilder", module = "matcher_py")]
pub struct PyMatcherBuilder {
    builder: MatcherBuilder<'static>,
}

#[pymethods]
impl PyMatcherBuilder {
    #[new]
    fn new() -> Self {
        Self {
            builder: MatcherBuilder::new(),
        }
    }

    fn add_rule(
        &mut self,
        id: u32,
        transform: &Bound<'_, PyAny>,
        expression: &str,
    ) -> PyResult<()> {
        let transform = extract_transform(transform)?;
        self.builder =
            std::mem::take(&mut self.builder).add_rule(id, transform, expression.to_owned());
        Ok(())
    }

    /// Compile and drain the builder, even if compilation fails.
    fn build(&mut self) -> PyResult<PyMatcher> {
        compile(std::mem::take(&mut self.builder))
    }
}

fn compile(builder: MatcherBuilder<'_>) -> PyResult<PyMatcher> {
    builder
        .build()
        .map(|matcher| PyMatcher { matcher })
        .map_err(|e| PyValueError::new_err(e.to_string()))
}

/// Immutable matcher. Query methods release the GIL.
#[pyclass(name = "Matcher", module = "matcher_py")]
pub struct PyMatcher {
    matcher: Matcher,
}

#[pymethods]
impl PyMatcher {
    /// Construct from a JSON table of transform bits to rule IDs to
    /// expressions.
    #[new]
    fn new(table_bytes: &[u8]) -> PyResult<Self> {
        let matcher = sonic_rs::from_slice(table_bytes)
            .map_err(|e| PyValueError::new_err(format!("Invalid rule table: {e}")))?;
        Ok(Self { matcher })
    }

    /// Construct directly from a nested dict.
    #[classmethod]
    fn from_dict(_cls: &Bound<'_, PyType>, table: &Bound<'_, PyDict>) -> PyResult<Self> {
        let mut builder = MatcherBuilder::new();
        for (transform, inner) in table.iter() {
            let transform = extract_transform(&transform)?;
            let inner: &Bound<'_, PyDict> = inner
                .cast()
                .map_err(|_| PyTypeError::new_err("table values must be dict[int, str]"))?;
            for (id, expression) in inner.iter() {
                builder =
                    builder.add_rule(id.extract()?, transform, expression.extract::<String>()?);
            }
        }
        compile(builder)
    }

    fn __getnewargs__(&self, py: Python<'_>) -> PyResult<(Py<PyBytes>,)> {
        let bytes =
            sonic_rs::to_vec(&self.matcher).map_err(|e| PyValueError::new_err(e.to_string()))?;
        Ok((PyBytes::new(py, &bytes).into(),))
    }

    fn __reduce__(&self, py: Python<'_>) -> PyResult<(Py<PyType>, (Py<PyBytes>,))> {
        Ok((
            py.get_type::<PyMatcher>().unbind(),
            self.__getnewargs__(py)?,
        ))
    }

    fn __repr__(&self) -> String {
        format!("Matcher(rules={})", self.matcher.rules().len())
    }

    fn rule(&self, id: u32) -> Option<PyRule> {
        self.matcher.rule(id).map(|rule| PyRule {
            id: rule.id,
            expression: rule.expression.to_owned(),
            transform: rule.transform,
        })
    }

    /// Summarize the compiled rule count and transformation flags.
    fn stats<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let stats = PyDict::new(py);
        stats.set_item("rule_count", self.matcher.rules().len())?;
        let mut transforms: Vec<u32> = self
            .matcher
            .rules()
            .map(|rule| u32::from(rule.transform.bits()))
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
fn matcher_py(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    let members = PyDict::new(py);
    for (name, transform) in [
        ("NONE", Transform::NONE),
        ("VARIANT_NORM", Transform::VARIANT_NORM),
        ("DELETE", Transform::DELETE),
        ("NORMALIZE", Transform::NORMALIZE),
        ("DELETE_NORMALIZE", Transform::DELETE_NORMALIZE),
        (
            "VARIANT_NORM_DELETE_NORMALIZE",
            Transform::VARIANT_NORM_DELETE_NORMALIZE,
        ),
        ("ROMANIZE", Transform::ROMANIZE),
        ("ROMANIZE_CHAR", Transform::ROMANIZE_CHAR),
        ("EMOJI_NORM", Transform::EMOJI_NORM),
        ("DIACRITIC", Transform::DIACRITIC),
        ("CONFUSABLE", Transform::CONFUSABLE),
        ("NUMBER", Transform::NUMBER),
    ] {
        members.set_item(name, transform.bits())?;
    }
    let kwargs = PyDict::new(py);
    kwargs.set_item("module", "matcher_py")?;
    let transform = py
        .import("enum")?
        .getattr("IntFlag")?
        .call(("Transform", members), Some(&kwargs))?;
    m.add("Transform", transform)?;
    m.add_class::<PyMatcher>()?;
    m.add_class::<PyMatcherBuilder>()?;
    m.add_class::<PyMatch>()?;
    m.add_class::<PyRule>()?;
    Ok(())
}
