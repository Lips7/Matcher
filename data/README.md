# Benchmark data

Run `MATCHER_BACKEND=llvm just check-corpus` from the repository root. It
prepares inputs under `target/bench-data`, verifies that the development and
holdout splits are disjoint and reproducible, then checks both splits without
timing queries. The [preparation script](../scripts/perf/prepare_bench.py)
pins SHA-256 checksums for the six local files and the downloaded samples'
upstream sources. Normal runs use the local copies.

[Expected results](../matcher_rs/benches/corpus/proofs.tsv) include separate
columns for document and match evidence (`proof`) and the ordered rule table
(`dictionary`). Both must match, including for cases with no hits. Review any
changed rows against an independent reference before updating the file.

## Short texts

- [BANKING77](https://huggingface.co/datasets/PolyAI/banking77), © PolyAI,
  [Casanueva et al.](https://arxiv.org/abs/2003.04807),
  [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
  [banking77-sample.csv](corpus/banking77-sample.csv) uses train and test
  data from the [pinned revision](https://github.com/PolyAI-LDN/task-specific-datasets/tree/9d081458ff52e53cf7e848f414e6e9344e4e6696/banking_data).
- [MASSIVE 1.1](https://huggingface.co/datasets/AmazonScience/massive),
  © Amazon.com Inc. or its affiliates, [FitzGerald et al.](https://arxiv.org/abs/2204.08582),
  [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
  [massive-zh-cn-sample.csv](corpus/massive-zh-cn-sample.csv) uses the zh-CN
  development and test partitions from the [official archive](https://amazon-massive-nlu-dataset.s3.amazonaws.com/amazon-massive-dataset-1.1.tar.gz).

Each CSV retains intent labels. We normalized whitespace, removed case-folded
duplicates across splits and sampled 256 utterances per split by cycling
through intents in deterministic hash order. These subsets serve local
benchmarks. Use the upstream partitions for official evaluations.

## Long texts and dictionaries

- [sherlock.txt](corpus/sherlock.txt) contains Arthur Conan Doyle's
  *The Adventures of Sherlock Holmes*, [Project Gutenberg eBook 1661](https://www.gutenberg.org/ebooks/1661).
  The file includes its original license. The benchmark samples passages
  between the Gutenberg start and end markers.
- [jieba.txt](dictionaries/jieba.txt) matches the first whitespace-delimited
  field of every row in [jieba v0.42.1 dict.txt](https://github.com/fxsjy/jieba/blob/v0.42.1/jieba/dict.txt),
  joined with LF and no trailing newline. The upstream file's SHA-256 is
  `7197c3211ddd98962b036cdf40324d1ea2bfaa12bd028e68faa70111a88e12a8`.
  See the [MIT license](dictionaries/jieba.LICENSE), © 2013 Sun Junyi.
- [dictionary.txt](dictionaries/dictionary.txt) is the English word list added
  in commit `bfaa4e7`. Its original source and redistribution terms remain
  unverified.

### Chinese long passages

[kubernetes-zh-cn.txt](corpus/kubernetes-zh-cn.txt) contains adapted passages
from the [Kubernetes documentation](https://kubernetes.io/zh-cn/docs/concepts/),
© The Kubernetes Authors, under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
The [upstream license](https://github.com/kubernetes/website/blob/6328c9c8f33fb88f1aad816bc9e4911da9f3678b/LICENSE)
and the source links below refer to the same revision.

Each line comes from one article. We removed front matter, comments, fenced
code and most formatting, retained Chinese prose with inline technical terms,
and joined lines with spaces through the first sentence-ending line at or
after 8 KiB. Odd lines form the development split and even lines form the
holdout split. These passages measure mixed Chinese and technical vocabulary.
They do not represent general fiction or conversational text.

| Development article | Holdout article |
| --- | --- |
| [services-networking/service](https://github.com/kubernetes/website/blob/6328c9c8f33fb88f1aad816bc9e4911da9f3678b/content/zh-cn/docs/concepts/services-networking/service.md) | [storage/persistent-volumes](https://github.com/kubernetes/website/blob/6328c9c8f33fb88f1aad816bc9e4911da9f3678b/content/zh-cn/docs/concepts/storage/persistent-volumes.md) |
| [workloads/controllers/deployment](https://github.com/kubernetes/website/blob/6328c9c8f33fb88f1aad816bc9e4911da9f3678b/content/zh-cn/docs/concepts/workloads/controllers/deployment.md) | [configuration/secret](https://github.com/kubernetes/website/blob/6328c9c8f33fb88f1aad816bc9e4911da9f3678b/content/zh-cn/docs/concepts/configuration/secret.md) |
| [scheduling-eviction/assign-pod-node](https://github.com/kubernetes/website/blob/6328c9c8f33fb88f1aad816bc9e4911da9f3678b/content/zh-cn/docs/concepts/scheduling-eviction/assign-pod-node.md) | [cluster-administration/logging](https://github.com/kubernetes/website/blob/6328c9c8f33fb88f1aad816bc9e4911da9f3678b/content/zh-cn/docs/concepts/cluster-administration/logging.md) |
| [architecture/nodes](https://github.com/kubernetes/website/blob/6328c9c8f33fb88f1aad816bc9e4911da9f3678b/content/zh-cn/docs/concepts/architecture/nodes.md) | [workloads/pods/pod-lifecycle](https://github.com/kubernetes/website/blob/6328c9c8f33fb88f1aad816bc9e4911da9f3678b/content/zh-cn/docs/concepts/workloads/pods/pod-lifecycle.md) |
| [services-networking/ingress](https://github.com/kubernetes/website/blob/6328c9c8f33fb88f1aad816bc9e4911da9f3678b/content/zh-cn/docs/concepts/services-networking/ingress.md) | [storage/volumes](https://github.com/kubernetes/website/blob/6328c9c8f33fb88f1aad816bc9e4911da9f3678b/content/zh-cn/docs/concepts/storage/volumes.md) |
| [scheduling-eviction/node-pressure-eviction](https://github.com/kubernetes/website/blob/6328c9c8f33fb88f1aad816bc9e4911da9f3678b/content/zh-cn/docs/concepts/scheduling-eviction/node-pressure-eviction.md) | [configuration/manage-resources-containers](https://github.com/kubernetes/website/blob/6328c9c8f33fb88f1aad816bc9e4911da9f3678b/content/zh-cn/docs/concepts/configuration/manage-resources-containers.md) |
| [workloads/controllers/job](https://github.com/kubernetes/website/blob/6328c9c8f33fb88f1aad816bc9e4911da9f3678b/content/zh-cn/docs/concepts/workloads/controllers/job.md) | [policy/resource-quotas](https://github.com/kubernetes/website/blob/6328c9c8f33fb88f1aad816bc9e4911da9f3678b/content/zh-cn/docs/concepts/policy/resource-quotas.md) |
| [containers/images](https://github.com/kubernetes/website/blob/6328c9c8f33fb88f1aad816bc9e4911da9f3678b/content/zh-cn/docs/concepts/containers/images.md) | [workloads/controllers/statefulset](https://github.com/kubernetes/website/blob/6328c9c8f33fb88f1aad816bc9e4911da9f3678b/content/zh-cn/docs/concepts/workloads/controllers/statefulset.md) |

The project's code licenses do not establish rights to third-party data.
The Rust crate and Python distributions do not require these benchmark inputs.
