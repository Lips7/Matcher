//! Python bindings for the matcher engine.
use matcher_rs::{
    Matcher, MatcherBuilder, MatcherError, RuleField, RuleFields, RuleId, RuleKind, Transform,
};
use pyo3::{
    Bound,
    exceptions::{PyRuntimeError, PyValueError},
    prelude::{Py, PyAny, PyModule, PyResult, Python, pyclass, pymethods, pymodule},
    pybacked::PyBackedStr,
    types::{PyAnyMethods, PyBool, PyBytes, PyDict, PyDictMethods, PyInt, PyModuleMethods, PyType},
};

fn extract_unsigned<T>(obj: &Bound<'_, PyAny>, name: &str) -> PyResult<T>
where
    for<'a, 'py> T: pyo3::FromPyObject<'a, 'py>,
{
    if !obj.is_instance_of::<PyInt>() || obj.is_instance_of::<PyBool>() {
        return Err(pyo3::exceptions::PyTypeError::new_err(format!(
            "{name} must be an integer"
        )));
    }
    obj.extract::<T>()
        .map_err(|_| PyValueError::new_err(format!("{name} is out of range")))
}

fn extract_transform(obj: &Bound<'_, PyAny>) -> PyResult<u16> {
    extract_unsigned::<u16>(obj, "transform")
}

fn value_hash(value: impl std::hash::Hash) -> isize {
    use std::hash::{DefaultHasher, Hasher};
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    let hash = hasher.finish() as isize;
    if hash == -1 { -2 } else { hash }
}

fn transform_object(py: Python<'_>, transform: Transform) -> PyResult<Py<PyAny>> {
    Ok(py
        .import("matcher_py")?
        .getattr("Transform")?
        .call1((transform.bits(),))?
        .unbind())
}

/// A matching rule's half-open UTF-8 byte range in the original text.
#[pyclass(name = "Match", module = "matcher_py", frozen, eq)]
#[derive(PartialEq, Eq, Hash)]
pub struct PyMatch {
    #[pyo3(get)]
    id: RuleId,
    #[pyo3(get)]
    start: usize,
    #[pyo3(get)]
    end: usize,
}

#[pymethods]
impl PyMatch {
    fn __hash__(&self) -> isize {
        value_hash(self)
    }
    fn __repr__(&self) -> String {
        format!(
            "Match(id={}, start={}, end={})",
            self.id, self.start, self.end
        )
    }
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
#[pyclass(name = "Rule", module = "matcher_py", frozen, eq)]
#[derive(PartialEq, Eq, Hash)]
pub struct PyRule {
    #[pyo3(get)]
    id: RuleId,
    #[pyo3(get)]
    text: String,
    kind: RuleKind,
    transform: Transform,
}

#[pymethods]
impl PyRule {
    fn __hash__(&self) -> isize {
        value_hash(self)
    }
    fn __repr__(&self) -> String {
        format!(
            "Rule(id={}, text={:?}, kind={:?}, transform={})",
            self.id,
            self.text,
            self.kind,
            self.transform.bits()
        )
    }
    #[getter]
    fn kind(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let name = self.kind.field_name().to_ascii_uppercase();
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

impl PyMatcherBuilder {
    fn add(
        &mut self,
        id: &Bound<'_, PyAny>,
        transform: &Bound<'_, PyAny>,
        kind: RuleKind,
        text: &str,
    ) -> PyResult<()> {
        let id = extract_unsigned::<RuleId>(id, "id")?;
        let bits = extract_transform(transform)?;
        self.builder = std::mem::take(&mut self.builder).add_raw(id, bits, kind, text.to_owned());
        Ok(())
    }
}

#[pymethods]
impl PyMatcherBuilder {
    #[new]
    fn new() -> Self {
        Self {
            builder: MatcherBuilder::new(),
        }
    }

    fn add_expression(
        &mut self,
        id: &Bound<'_, PyAny>,
        transform: &Bound<'_, PyAny>,
        expression: &str,
    ) -> PyResult<()> {
        self.add(id, transform, RuleKind::Expression, expression)
    }

    /// Add literal text without interpreting rule syntax.
    fn add_literal(
        &mut self,
        id: &Bound<'_, PyAny>,
        transform: &Bound<'_, PyAny>,
        literal: &str,
    ) -> PyResult<()> {
        self.add(id, transform, RuleKind::Literal, literal)
    }

    /// Compile and drain the builder, even if compilation fails.
    fn build(&mut self, py: Python<'_>) -> PyResult<PyMatcher> {
        let builder = std::mem::take(&mut self.builder);
        py.detach(|| compile(builder))
    }
}

fn build_error(error: MatcherError) -> pyo3::PyErr {
    match error {
        MatcherError::AutomatonBuild { .. } => PyRuntimeError::new_err(error.to_string()),
        _ => PyValueError::new_err(error.to_string()),
    }
}

fn compile(builder: MatcherBuilder<'_>) -> PyResult<PyMatcher> {
    builder
        .build()
        .map(|matcher| PyMatcher { matcher })
        .map_err(build_error)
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
            .detach(|| {
                sonic_rs::from_slice::<MatcherBuilder<'static>>(rules_bytes)
                    .map_err(|e| MatcherError::InvalidTable {
                        reason: e.to_string(),
                    })?
                    .build()
            })
            .map_err(build_error)?;
        Ok(Self { matcher })
    }

    /// Construct from a sequence of rule dictionaries.
    #[classmethod]
    fn from_rules(
        _cls: &Bound<'_, PyType>,
        py: Python<'_>,
        rules: Vec<Bound<'_, PyAny>>,
    ) -> PyResult<Self> {
        let mut builder = MatcherBuilder::new();
        for item in rules {
            let rule: &Bound<'_, PyDict> = item
                .cast()
                .map_err(|_| PyValueError::new_err("each rule must be a dict"))?;
            let mut row = RuleFields::default();
            for (key, value) in rule.iter() {
                let key = key.extract::<&str>()?;
                match RuleField::parse(key).map_err(PyValueError::new_err)? {
                    RuleField::Id => row.id(extract_unsigned(&value, key)?),
                    RuleField::Transform => row.transform(extract_transform(&value)?),
                    RuleField::Text(kind) => row.text(kind, value.extract()?),
                }
                .map_err(PyValueError::new_err)?;
            }
            row.append(&mut builder).map_err(PyValueError::new_err)?;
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

    fn rule(&self, id: &Bound<'_, PyAny>) -> PyResult<Option<PyRule>> {
        let id = extract_unsigned::<RuleId>(id, "id")?;
        Ok(self.matcher.rule(id).map(|rule| PyRule {
            id: rule.id,
            text: rule.text.to_owned(),
            kind: rule.kind,
            transform: rule.transform,
        }))
    }

    fn is_match(&self, py: Python<'_>, text: &str) -> bool {
        py.detach(|| self.matcher.is_match(text))
    }

    fn find_any(&self, py: Python<'_>, text: &str) -> Option<RuleId> {
        py.detach(|| self.matcher.find_any(text))
    }

    fn match_ids(&self, py: Python<'_>, text: &str) -> Vec<RuleId> {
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

    fn batch_find_any(&self, py: Python<'_>, texts: Vec<PyBackedStr>) -> Vec<Option<RuleId>> {
        self.batch(py, texts, Matcher::batch_find_any)
    }

    fn batch_match_ids(&self, py: Python<'_>, texts: Vec<PyBackedStr>) -> Vec<Vec<RuleId>> {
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
    for &(name, flag) in Transform::FLAGS {
        members.set_item(name, flag.bits())?;
    }
    let kwargs = PyDict::new(py);
    kwargs.set_item("module", "matcher_py")?;
    let transform = py
        .import("enum")?
        .getattr("IntFlag")?
        .call(("Transform", members), Some(&kwargs))?;
    m.add("Transform", transform)?;
    let kinds = PyDict::new(py);
    for (index, kind) in RuleKind::KINDS.into_iter().enumerate() {
        kinds.set_item(kind.field_name().to_ascii_uppercase(), index)?;
    }
    let kind = py
        .import("enum")?
        .getattr("Enum")?
        .call(("RuleKind", kinds), Some(&kwargs))?;
    m.add("RuleKind", kind)?;
    let typing = py.import("typing")?;
    let input_type = |name: &str, field: &str| -> PyResult<_> {
        let fields = PyDict::new(py);
        fields.set_item("id", py.get_type::<PyInt>())?;
        fields.set_item("transform", py.get_type::<PyInt>())?;
        fields.set_item(field, py.get_type::<pyo3::types::PyString>())?;
        let ty = typing.getattr("TypedDict")?.call1((name, fields))?;
        ty.setattr("__module__", "matcher_py")?;
        Ok(ty)
    };
    let literal = input_type("LiteralRule", RuleKind::Literal.field_name())?;
    let expression = input_type("ExpressionRule", RuleKind::Expression.field_name())?;
    let rule_input = typing
        .getattr("Union")?
        .get_item((literal.clone(), expression.clone()))?;
    m.add("LiteralRule", literal)?;
    m.add("ExpressionRule", expression)?;
    m.add("RuleInput", rule_input)?;
    m.add_class::<PyMatcher>()?;
    m.add_class::<PyMatcherBuilder>()?;
    m.add_class::<PyMatch>()?;
    m.add_class::<PyRule>()?;
    Ok(())
}
