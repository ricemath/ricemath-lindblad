I will inspect Python packaging, generated-file workflow, gate steps, and repository tests.
I will add strict Pyright verifytypes enforcement and repair reported public annotations only.
I will keep generated stubs and source aligned, then run focused checks within session budget.
Added Pyright to mandatory tools, pinned its CI installer, and guarded the type step in prerequisite tests.
The prerequisite regression suite passes 75/75; Pyright reports 100 percent across 95 exported names.
Ruff lint passes; format check reports two pre-existing Python files outside requested formatting scope. No type or stub edits were needed.
