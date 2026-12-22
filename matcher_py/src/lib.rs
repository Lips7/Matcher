//! Python bindings for the matcher engine.
use matcher_rs::{Matcher, MatcherBuilder, RuleKind, Transform};
use pyo3::{
    Bound,
    exceptions::PyValueError,
    prelude::{Py, PyAny, PyModule, PyResult, Python, pyclass, pymethods, pymodule},
    pybacked::PyBackedStr,
    types::{
        PyAnyMethods, PyBytes, PyDict, PyDictMethods, PyList, PyListMethods, PyModuleMethods,
        PyType,
    },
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

/// Original rule text, kind and canonical transform.
#[pyclass(name = "Rule", module = "matcher_py", frozen)]
pub struct PyRule {
    #[pyo3(get)]
    id: u32,
    #[pyo3(get)]
    text: String,
    kind: RuleKind,
    transform: Transform,
}

#[pymethods]
impl PyRule {
    #[getter]
    fn kind(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let name = match self.kind {
            RuleKind::Literal => "LITERAL",
            RuleKind::Expression => "EXPRESSION",
        };
        Ok(py
            .import("matcher_py")?
            .getattr("RuleKind")?
            .getattr(name)?
            .unbind())
    }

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

    /// Add literal text without interpreting rule syntax.
    fn add_literal(
        &mut self,
        id: u32,
        transform: &Bound<'_, PyAny>,
        literal: &str,
    ) -> PyResult<()> {
        let transform = extract_transform(transform)?;
        self.builder =
            std::mem::take(&mut self.builder).add_literal(id, transform, literal.to_owned());
        Ok(())
    }

    /// Compile and drain the builder, even if compilation fails.
    fn build(&mut self, py: Python<'_>) -> PyResult<PyMatcher> {
        let builder = std::mem::take(&mut self.builder);
        py.detach(|| compile(builder))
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
    /// Construct from a JSON list of rules.
    #[new]
    fn new(py: Python<'_>, rules_bytes: &[u8]) -> PyResult<Self> {
        let matcher = py
            .detach(|| sonic_rs::from_slice(rules_bytes))
            .map_err(|e| PyValueError::new_err(format!("Invalid rule list: {e}")))?;
        Ok(Self { matcher })
    }

    /// Construct from a list of rule dictionaries.
    #[classmethod]
    fn from_rules(
        _cls: &Bound<'_, PyType>,
        py: Python<'_>,
        rules: &Bound<'_, PyList>,
    ) -> PyResult<Self> {
        let mut builder = MatcherBuilder::new();
        for item in rules.iter() {
            let rule: &Bound<'_, PyDict> = item
                .cast()
                .map_err(|_| PyValueError::new_err("each rule must be a dict"))?;
            if rule.len() != 3 {
                return Err(PyValueError::new_err(
                    "rule requires id, transform and one of literal or expression",
                ));
            }
            let id = rule
                .get_item("id")?
                .ok_or_else(|| PyValueError::new_err("missing id"))?
                .extract::<u32>()?;
            let transform = extract_transform(
                &rule
                    .get_item("transform")?
                    .ok_or_else(|| PyValueError::new_err("missing transform"))?,
            )?;
            let literal = rule.get_item("literal")?;
            let expression = rule.get_item("expression")?;
            builder = match (literal, expression) {
                (Some(text), None) => builder.add_literal(id, transform, text.extract::<String>()?),
                (None, Some(text)) => builder.add_rule(id, transform, text.extract::<String>()?),
                _ => {
                    return Err(PyValueError::new_err(
                        "rule requires exactly one of literal or expression",
                    ));
                }
            };
        }
        py.detach(|| compile(builder))
    }

    fn __reduce__(&self, py: Python<'_>) -> PyResult<(Py<PyType>, (Py<PyBytes>,))> {
        let bytes = py
            .detach(|| sonic_rs::to_vec(&self.matcher))
            .map_err(|e| PyValueError::new_err(e.to_string()))?;
        Ok((
            py.get_type::<PyMatcher>().unbind(),
            (PyBytes::new(py, &bytes).into(),),
        ))
    }

    fn __repr__(&self) -> String {
        format!("{:?}", self.matcher)
    }

    fn rule(&self, id: u32) -> Option<PyRule> {
        self.matcher.rule(id).map(|rule| PyRule {
            id: rule.id,
            text: rule.text.to_owned(),
            kind: rule.kind,
            transform: rule.transform,
        })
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
        self.batch(py, texts, Matcher::batch_is_match)
    }

    fn batch_find_any(&self, py: Python<'_>, texts: Vec<PyBackedStr>) -> Vec<Option<u32>> {
        self.batch(py, texts, Matcher::batch_find_any)
    }

    fn batch_match_ids(&self, py: Python<'_>, texts: Vec<PyBackedStr>) -> Vec<Vec<u32>> {
        self.batch(py, texts, Matcher::batch_match_ids)
    }

    fn batch_find(&self, py: Python<'_>, texts: Vec<PyBackedStr>) -> Vec<Option<PyMatch>> {
        self.batch(py, texts, Matcher::batch_find)
            .into_iter()
            .map(|hit| hit.map(Into::into))
            .collect()
    }

    fn batch_find_all(&self, py: Python<'_>, texts: Vec<PyBackedStr>) -> Vec<Vec<PyMatch>> {
        self.batch(py, texts, Matcher::batch_find_all)
            .into_iter()
            .map(|row| row.into_iter().map(Into::into).collect())
            .collect()
    }
}

impl PyMatcher {
    fn batch<T: Send>(
        &self,
        py: Python<'_>,
        texts: Vec<PyBackedStr>,
        query: impl FnOnce(&Matcher, &[&str]) -> T + Send,
    ) -> T {
        py.detach(|| {
            let refs: Vec<&str> = texts.iter().map(|s| &**s).collect();
            query(&self.matcher, &refs)
        })
    }
}

#[pymodule]
fn matcher_py(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    let members = PyDict::new(py);
    for flag in <Transform as bitflags::Flags>::FLAGS {
        members.set_item(flag.name(), flag.value().bits())?;
    }
    let kwargs = PyDict::new(py);
    kwargs.set_item("module", "matcher_py")?;
    let transform = py
        .import("enum")?
        .getattr("IntFlag")?
        .call(("Transform", members), Some(&kwargs))?;
    m.add("Transform", transform)?;
    let kinds = PyDict::new(py);
    kinds.set_item("LITERAL", 0)?;
    kinds.set_item("EXPRESSION", 1)?;
    let kind = py
        .import("enum")?
        .getattr("IntEnum")?
        .call(("RuleKind", kinds), Some(&kwargs))?;
    m.add("RuleKind", kind)?;
    m.add_class::<PyMatcher>()?;
    m.add_class::<PyMatcherBuilder>()?;
    m.add_class::<PyMatch>()?;
    m.add_class::<PyRule>()?;
    Ok(())
}
