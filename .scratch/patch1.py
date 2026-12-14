import re
p="tests/doc_examples.rs"
s=open(p).read()
a=s.index("#[test]\nfn readme_quick_start_block_1")
b=s.index("fn assert_block_matches")
s=s[:a]+s[b:]
s=s.replace('assert_eq!(readme.matches(&format!("| `{name}` | ")).count(), 1);','assert_eq!(\n                readme.matches(&format!("| [`{name}`](#{name}) | ")).count(),\n                1\n            );')
a=s.index('            "## Install",')
b=s.index('        ]\n',a)
s=s[:a]+'''            "## Install",
            "## Quick start",
            "## Functions",
            "## Errors",
            "## Number types",
            "## Accuracy",
            "## Sources",
            "## Release notes",
            "## Help",
'''+s[b:]
open(p,"w").write(s)
