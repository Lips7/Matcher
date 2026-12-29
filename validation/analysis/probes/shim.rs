// Independent parser for the pinned normalization text. Only the sparse
// page indicator and read lookup are needed by the candidate.
use std::{collections::BTreeMap,sync::LazyLock};
struct Map {
    top: Vec<[u8;2]>,
    values: BTreeMap<char, &'static str>,
}
impl Map {
    fn lookup(&self,ch: char)->Option<&'static str> { self.values.get(&ch).copied() }
}
static NORMALIZE: LazyLock<Map> = LazyLock::new(||{
    let mut top=vec![[0,0];4352];
    let mut values=BTreeMap::new();
    for line in include_str!(env!("PINNED_NORMALIZE")).lines() {
        let (key,out)=line.split_once('\t').unwrap();
        let key=key.parse::<char>().unwrap();
        top[key as usize/256]=[1,0];values.insert(key,out);
    }
    assert_eq!(values.len(),6432);
    Map{top,values}
});
