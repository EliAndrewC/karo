# 532-factory-own-project: Overhaul

**Phase**: over

### 532 Questions: Overhaul, rollout (docs/process/question-lists/overhaul.md)

How to answer: docs/process/question-lists/answering.md. Asked: 10.

10. **Is the old form gone everywhere?**
   - **Answer**: Not wholly, by one count: `make split-count` on 2026-12-31 tells 0 ties by dependencies, candidates and needs, but 14 plain path ties and 36 plain word ties in the factory's code, most in `rust/gate/crates/core/merge-reasons.json`, come since T30 closed the stage at none; S3455 removes or excepts each with its reason. The tools that served the old form (split-count, split-rename) are deleted by S2919.
