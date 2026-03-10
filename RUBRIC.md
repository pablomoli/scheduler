# Grading Rubric

## Correctness of Final Code — 30 points

Each algorithm is tested independently against provided test cases.  
**10 points per algorithm.** Points deducted for incorrect output lines.

| Test | Points |
|---|---|
| FCFS — 2-process load | 3 |
| FCFS — 5-process load | 3 |
| FCFS — flawless completion (edge cases, no crashes) | 1 |
| SJF (preemptive) — 2-process load | 3 |
| SJF (preemptive) — 5-process load | 3 |
| SJF (preemptive) — 10-process load | 3 |
| SJF — flawless completion (edge cases, no crashes) | 1 |
| RR — 2-process load | 3 |
| RR — 5-process load | 3 |
| RR — 10-process load | 3 |
| RR — flawless completion (edge cases, no crashes) | 1 |
| **Total** | **30** |

---

## Written Evaluation — 60 points

Address each of the six areas below in your report. Each is worth **10 points**.

---

### 1. Correctness (10 pts)

> Does the code perform the intended task correctly? Are there any bugs or errors that need to be fixed?

**Full marks (10):** Detailed description of AI/tool output, specific identification of what was wrong, and a clear account of how it was fixed (via re-prompting or manual correction).  
**Adequate (7):** Both questions addressed but with minimal detail.  
**Partial (5):** Both questions answered with no elaboration.  
**No marks (0):** Not addressed.

---

### 2. Efficiency (10 pts)

> Is the code efficient? Does it avoid unnecessary computations or data structures? Can it be optimized?

**Full marks (10):** Issue addressed.  
**No marks (0):** Not addressed.

*(Binary evaluation.)*

---

### 3. Readability (10 pts)

> Is the code well-organized, documented, and easy to understand? Does it use meaningful variable names, avoid duplication, and maintain consistent style?

**Full marks (10):** All points addressed with supporting discussion and specific examples (e.g., naming conventions, comment quality, structure).  
**Adequate (7):** Most points addressed with meaningful commentary.  
**Partial (5):** Questions answered without elaboration.  
**No marks (0):** Not addressed.

---

### 4. Completeness (10 pts)

> Does the code handle edge cases and error conditions? Is it flexible for varied inputs? What happens with missing or malformed input? Does it handle race conditions (simultaneous schedulable processes)?

**Full marks (10):** All points addressed with supporting discussion.  
**Adequate (7):** Most points addressed.  
**Partial (5):** Questions answered without detail.  
**No marks (0):** Not addressed.

*(Previously labeled "Innovation" — for this Rust/solo version, focus on completeness and robustness.)*

---

### 5. Learning Assistance (10 pts)

> Did you need AI assistance or additional resources to learn Rust concepts used in the implementation? Describe what you learned, whether you felt you could ship production code in a language you don't know, and what limitations you foresee in AI-assisted development.

**Full marks (10):** Thoughtful reflection with specific examples from your experience.  
**Adequate (7):** Most points addressed.  
**Partial (5):** Surface-level answers only.  
**No marks (0):** Not addressed.

---

### 6. Overall Quality & Final Recommendation (10 pts)

> Based on all criteria above: How do you rate the final code quality? What would you improve? How was your overall experience? Was AI assistance easier or harder than expected? What would you do differently?

**Full marks (10):** All points addressed with insight and supporting discussion.  
**Adequate (7):** Most points addressed with some commentary.  
**Partial (5):** Answered without elaboration.  
**No marks (0):** Not addressed.

---

## Bonus Points — up to 10 pts

Extra credit for novel features such as:

| Feature | Notes |
|---|---|
| Enhanced output rendering | Colored terminal output (ANSI codes), tables, or Markdown-formatted `.out` |
| Additional scheduling algorithms | e.g., Linux CFS, MLFQ, Priority Scheduling |
| GUI or TUI | e.g., using `ratatui` or similar Rust TUI crate |
| Gantt chart output | ASCII or rendered timeline of CPU usage |
| Animated simulation | Tick-by-tick display with delay |

---

## Summary

| Category | Points |
|---|---|
| Correctness (code runs against test cases) | 30 |
| Correctness evaluation (written) | 10 |
| Efficiency evaluation (written) | 10 |
| Readability evaluation (written) | 10 |
| Completeness evaluation (written) | 10 |
| Learning assistance (written) | 10 |
| Overall quality (written) | 10 |
| **Total** | **90** |
| Bonus | +10 |
