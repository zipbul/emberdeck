# What development knowledge coding agents need in writing: the evidence

Date: 2026-11-16. Question (owner): which development knowledge do AI coding agents (Claude Code, Codex) actually need
in writing, what happens to their results when it is missing, and can adding documents hurt? Method: primary sources
only (arXiv full text read from the arXiv HTML or PDF of the version named, vendor documentation fetched today, the
original martinfowler.com articles). Quotes are exact and give their location. Inferences are marked *(inference)*.
Anything I could not read is marked **not verified**.

## Answer

1. **Always-loaded context files (AGENTS.md, CLAUDE.md) do not measurably raise task success** in the controlled
   studies that exist. All of them use Python or TypeScript repositories, small tasks and 2025–2026 frontier models.
   The largest study (Gloaguen et al., 438 tasks, 4 agents) finds LLM-written files change success by −0.5 / −2 pp and
   developer-written files by +2.4 pp, neither significant. Files cost **+19–23 %** in inference. A two-agent ablation
   (Khatri, 288 runs) bounds the effect to ≤10–15 pp. A single-agent study (Lulla et al.) reports −28.64 % median
   runtime and −16.58 % median output tokens with the file, but did not measure correctness.
2. **Agents do follow what is written.** Mentioned tools are used 1.6 vs <0.01 times per task, and a formatting
   rule's violation rate fell from 60.82 % to 11.03 % in one repository. Following instructions has a price: more
   tests, more exploration, +14–22 % reasoning tokens. Following is also incomplete. A trivial CLAUDE.md annotation rule
   was obeyed in 60–68 % of functions, and 33 % of patches broke constraints written in AGENTS.md until deterministic
   checks were added.
3. **Repository overviews and architecture maps are the weakest content.** They do not shorten the path to the
   relevant file. Agents read the repository themselves, and Anthropic now tells users not to describe "architecture and
   file layout". Overviews help only when the repository has **no other documentation** (+2.7 %).
4. **Knowledge that cannot be read from the code does change results**, but the evidence is thinner. This covers the
   intended architecture of a system not yet built, behaviour the task must have, and decisions made outside the repo.
   - Without architecture guidance an agent "invents no architecture" (judge score 5.08 vs 8.42, n = 3).
   - Missing behaviour detail lowers SWE-bench resolution, and recovering it through interaction improves resolution
     by up to 74 %.
   - The never-solved simple tasks fail on choosing the wrong architectural layer (10 of 12).
   - No controlled study isolates the effect of **written design rationale** on coding-agent outcomes **(not found)**.
     LLMs reconstruct actual rationale poorly (precision 0.267–0.278).
5. **More documents can hurt.**
   - Cost rises with every always-loaded file.
   - Required structural constraints lower functional pass rates by ~27 pp.
   - Long inputs degrade recall: Lost in the Middle and Context Rot, from non-agentic QA tasks.
   - Contradictions make Claude "pick one arbitrarily" (vendor statement).
   - SDD tools produced verbose, repetitive Markdown that Böckeler found harder to review than code. Their agents both
     ignored and over-followed specs.
   - Within 25–500 lines, CLAUDE.md length and instruction position showed **no detectable** effect on adherence to a
     single rule.

## 1. Empirical studies of repository context files

### 1.1 Gloaguen et al., "Evaluating AGENTS.md: Are Repository-Level Context Files Helpful for Coding Agents?"

arXiv 2602.11988, ETH Zurich and LogicStar.ai. I read **v3 (29 Sep 2026)**. A listing on iclr.cc/virtual/2026 was
seen in search, but the venue track is **not verified**.

**Scope.**

| Item | Value |
|---|---|
| Language | Python only |
| Agents and models | Claude Code with Sonnet-4.5; Codex with GPT-5.2 and GPT-5.1 mini; Qwen Code with Qwen3-30b-coder |
| Sampling | "We sample completions for each agent once." |
| SWE-bench Lite | "300 tasks sourced from GitHub issues across 11 popular Python repositories, none containing developer-provided context files" |
| CTXbench | "138 instances from 12 repositories, all containing developer-provided context files" |
| CTXbench task descriptions | LLM-standardised into 6 sections: description, steps to reproduce, expected behaviour, observed behaviour, specification, additional information |
| CTXbench codebases | mean 3337 files |
| CTXbench context files | mean 641.0 words (range 24–2003) (Table 1) |
| Conditions | None; LLM (generated with each agent's recommended `/init`); Dev (developer-committed) |

**Success rate (Table 5, % ± standard error).** The HTML labels the CTXbench rows "Plan-Bench".

| Benchmark | Condition | Sonnet-4.5 | GPT-5.2 | GPT-5.1 mini | Qwen3-30B |
|---|---|---|---|---|---|
| SWE-bench Lite | None | 59.9 ± 3.0 | 56.6 ± 2.9 | 47.7 ± 3.1 | 31.1 ± 2.7 |
| SWE-bench Lite | LLM | 58.7 ± 2.9 | 54.4 ± 2.9 | 47.6 ± 3.2 | 32.4 ± 2.7 |
| CTXbench | None | 73.2 ± 3.8 | 65.2 ± 4.1 | 54.3 ± 4.3 | 45.7 ± 4.3 |
| CTXbench | LLM | 65.2 ± 4.1 | 68.1 ± 4.0 | 50.7 ± 4.3 | 47.1 ± 4.3 |
| CTXbench | Dev | 70.3 ± 3.9 | 68.1 ± 4.0 | 55.8 ± 4.2 | 53.6 ± 4.3 |

**Headline quotes.**

- §4.2: "LLM-generated context files cause performance drops in 5 out of 8 settings across SWE-bench and CTXbench …
  the average resolution rate is reduced by 0.5% and 2% on average on SWE-bench and CTXbench, respectively." The
  significance tests are in Table 3 (two-sided Cochran-Mantel-Haenszel test):

  | Comparison | p |
  |---|---|
  | SWE-bench, None vs LLM | 0.87 |
  | CTXbench, None vs LLM | 0.37 |
  | CTXbench, None vs Dev | 0.21 |
  | CTXbench, LLM vs Dev | 0.038 |

- §4.2: "Developer-provided context files improve agent performance by 2.4% on average (p=21%), significantly
  outperforming LLM-generated ones (p=3.8%) … they improve performance for all agents but Claude Code."
- **Cost.** §4.2 says LLM files cause "a significant (p-value < 0.001%) cost increase of 20% and 23% on average".
  Developer files increase cost "on average by 3.34 steps and at most 19%". Table 6 shows every step and cost increase
  is significant (stratified permutation tests).
- **Reasoning tokens.** §4.3 says LLM files "increase the average number of reasoning tokens by 22% for GPT-5.2 and 10%
  for GPT-5.1 mini on SWE-bench (respectively 14% and 10% on CTXbench), and developer-provided context files increase
  it by 20% for GPT-5.2 and 2% for GPT-5.1 mini". The authors' explanation: "We hypothesize that these additional
  instructions make the task harder."
- **Conclusion.** §6 says: "LLM-generated context files have a marginal negative effect on task success rates, while
  developer-written ones provide a marginal performance gain, neither statistically significant."

**Instructions are followed (§4.3).**

- "uv is used 1.6 times per instance on average when mentioned in the context files, compared to fewer than 0.01 times
  when it is not mentioned, and repository-specific tools are used 2.5 times per instance on average when mentioned,
  compared to fewer than 0.05 times when they are not mentioned."
- With context files, "the coding agents run more tests … search more files (grep), read more files, and write more
  files."

**Overviews do not help (§4.3).**

- "Across the 12 developer-provided context files in CTXbench, 8 include a dedicated codebase overview."
- "100% of Sonnet-4.5-generated context files are flagged for overviews". This happens even though "the Claude Code
  prompt advocates for a high-level overview only and warns against listing components that are easily discoverable."
- On the steps taken before the agent first touches a file of the gold patch, "the context files do not meaningfully
  reduce this metric". The section concludes: "We conclude that context files are not effective at providing a
  repository overview."

**Content ablation (Appendix B, Table 7).** GPT-5.2 with an LLM-generated file; GPT-5.4 removed one category at a
time.

| Benchmark | Metric | Full | Without testing | Without overview | Without tooling |
|---|---|---|---|---|---|
| CTXbench | accuracy | 68.12 % | 66.67 % (p = 0.80) | 62.32 % (p = 0.15) | 63.77 % (p = 0.31) |
| CTXbench | cost | $0.4715 | $0.3730 (p = 0.023) | $0.4027 (p = 0.24) | $0.4815 (p = 0.97) |
| SWE-bench | accuracy | 54.36 % | 57.72 % (p = 0.099) | 54.20 % (p = 0.73) | 53.69 % (p = 0.85) |
| SWE-bench | cost | $0.3272 | $0.2756 (p = 0.0035) | $0.3018 (p = 0.10) | $0.2715 (p = 0.0012) |

"no category has a significant positive or negative effect on benchmark accuracy." Removing the overview moved
CTXbench accuracy −5.8 pp, which was not significant. This is the one hint, in the other direction, that overviews might
matter there *(inference from Table 7)*.

**Redundancy (Appendix B).**

- In this experiment all documentation was removed: ".md" files, example code and `docs/`. "In this setting, where
  context files are the only source of documentation available, we find that LLM-generated context files not only
  consistently improve performance by 2.7 % on average, but also outperform developer-written ones across settings."
- On file length: "We observe no clear dependency between the success rate or the per-instance cost and the context
  file length."

**Recommendations.**

- §1: "Human-written context files should only include instructions required for coding agents that are not already
  present in the README (e.g., specific conventions or non-functional requirements)".
- Abstract: "context files are useful for specifying non-standard coding practices".
- §6: files "should only contain specific additional instructions beyond what is already available in the codebase."

**Limitation (§5).** "Since this is a language that is widely represented in the training data, detailed knowledge
about tooling, dependencies, and other repository specifics might be present in the models' parametric knowledge,
nullifying the effect of context files." Efficiency and security were not evaluated.

**Version note.** v1 (12 Feb 2026) claimed more harm than v3. Its abstract said: "context files tend to reduce task
success rates … unnecessary requirements from context files make tasks harder, and human-written context files should
describe only minimal requirements." v3 softened this to "does not generally improve task success rates". Cite v3.

### 1.2 Lulla et al., "On the Impact of AGENTS.md Files on the Efficiency of AI Coding Agents"

arXiv 2601.20404 v2 (30 Mar 2026), a workshop paper (JAWs 2026).

**Scope.**

| Item | Value |
|---|---|
| Agent | Codex CLI with gpt-5.2-codex only |
| Sample | 10 repositories, 124 merged PRs, each ≤100 LoC and ≤5 files, code-only changes |
| Design | paired runs with and without the root AGENTS.md |
| File selection | only files that contain "(i) conventions and best practices, (ii) architecture and project structure, and (iii) project description" (§3.1.2) |
| Task statements | LLM-generated from the PR diff and the file tree |

**Result (abstract).** "the presence of AGENTS.md is associated with a lower median runtime (Δ 28.64 %) and reduced
output token consumption (Δ 16.58 %), while maintaining a comparable task completion behavior."

**Table 1.**

| Metric | Without | With | Significant |
|---|---|---|---|
| Median wall-clock time | 98.57 s | 70.34 s | yes (Wilcoxon p < 0.05) |
| Median output tokens | 2,925 | 2,440 | yes (Wilcoxon p < 0.05) |
| Median total tokens | 223,707 | 226,582 (−1.29 %) | no |

**Limit.** "A comprehensive evaluation of the output quality, e.g., the semantic correctness or the functional
equivalence to the merged PR, is beyond the scope of this paper." The phrase "comparable task completion" rests on a
manual sanity check of 50 tasks. The authors "speculate that some of the efficiency gains … arise because AGENTS.md
files describe repository structure and conventions upfront".

**Conflict with 1.1.** Gloaguen found +19–23 % cost and no faster localisation. The two studies differ in agent,
tasks, metric (cost vs. wall time and output tokens) and file selection. Khatri (1.3) attributes both effects to
"injection mechanics, not agent capability" (a hypothesis).

### 1.3 Khatri, "Do Context Files Help Coding Agents? A Two-Agent Ablation Study on Real Repositories"

arXiv 2607.27250 v1 (28 Jul 2026). Single independent author. The repository title says "REALM @ EMNLP 2026" **(venue
not verified)**.

**Scope.**

| Item | Value |
|---|---|
| Agents | Claude Code (claude-sonnet-4-6) and Codex CLI (gpt-5.5) |
| Repositories | 3 Python repositories (pdm, firebase-admin-python, opshin) |
| AGENTS.md size | 248–1236 words, rated "Good"/"Excellent" on the author's rubric |
| Runs | 15–17 tasks × 3 strategies × 3 repeats = 288 evaluated runs |
| Strategies | none / always_on (full file in the system prompt) / selective (wiki read on demand) |

**Correctness (Table 1).**

| Strategy | Claude | Codex |
|---|---|---|
| none | 53.3 % | 58.8 % |
| always_on | 55.6 % | 56.9 % |
| selective | 55.6 % | 52.9 % |
| omnibus p | 1.000 | 0.66 |

- Equivalence bounds: "bounds every pairwise strategy difference to < 10pp for Claude and < 15pp for Codex".
- Power: "Detecting Δ=10 pp at 80% power requires ∼120–200 tasks".

**Why the null (§5.1).** "None of these failures isolate a knowable-fact gap that an AGENTS.md could fill. They fail
on implementation skill—feature design, pattern selection, exact wiring—not on missing repository-private knowledge."
One example is task 907: "requires proactive auth-token refresh. The agent implemented reactive retry instead. Gap:
architectural pattern choice". That gap is a behaviour choice a behavioural requirement could state *(inference)*. The
probe (Table 4): "the real AGENTS.md never converts a near-miss to a pass on either agent". On task 907 Claude passed
2/3 with no context, 1/3 always-on and 0/3 selective.

**Where it helped (§4.2, exploratory, n = 5).** One file warned "the full test suite takes > 20 minutes". With that
warning, Claude's blind full-suite runs fell "none 3.67 → always_on 2.44 → selective 1.67" per cell and wall time fell
~24 %. On firebase the direction was opposite (+82 s), "a fast repository with little to warn about".

### 1.4 McMillan, "Instruction Adherence in Coding Agent Configuration Files: A Factorial Study of Four File-Structure Variables"

arXiv 2605.10039 (11 May 2026); PDF read.

**Scope.**

| Item | Value |
|---|---|
| Sessions | 1,650 Claude Code CLI sessions, 16,050 function-level observations |
| Codebases | 2 TypeScript codebases |
| Models | mainly Sonnet 4.6, with Opus 4.6 and 4.7 |
| Tasks | 5 |
| Measure | compliance with one trivial rule: insert `// @tracked` |

**Results.**

- **Baseline.** With no configuration file, emission was zero: "zero spontaneous emission of the annotation across
  1,669 function-level observations".
- **Compliance stays well below 100 %.** By file size (25 / 100 / 250 / 500 lines) compliance was "60.0%, 65.2%,
  67.7% and 64.0%" (GLMM p = 0.16). By position, from line 2 to line 250, it was "67.7%, 63.2%, 64.0%, 64.0% and
  61.8%" (p = 0.83).
- **No structural effect.** "None of the four structural variables or three two-way interactions … produces a
  detectable contrast after multiple-testing correction." The size and conflict nulls are "supported by
  affirmative-null Bayes factors (BF10 between 0.05 and 0.10)".
- **Decay within a session.** "each additional function the agent generates within a session is associated with
  approximately 5.6% lower odds of compliance per generation step (OR = 0.944)". This was found during analysis, not
  pre-specified.
- **Task identity dominates.** "Task identity is a stronger predictor of compliance than any structural variable … a
  26.2-percentage-point gap between two specific tasks".
- **Limit.** "whether and how it transfers to more demanding instructions … is an open question."

### 1.5 ContextCov, "Deriving and Enforcing Executable Constraints from Agent Instruction Files"

arXiv 2603.00822 v2 (4 May 2026).

**Scope.**

| Item | Value |
|---|---|
| Benchmark | SWE-bench Lite: 300 tasks, 12 repositories |
| Agent | OpenCode with GPT-5.2 |
| AGENTS.md files | generated from each repository's CONTRIBUTING, lint and CI configuration |
| Violation checks | the tool's own extracted checks, with 82.81 % extraction precision on 384 human-annotated samples |

**Compliance (§4.3).** "ContextCov achieves 88.3% compliance compared to 67.0% (vanilla) and 50.3% (LLM Reflection).
Notably, LLM Reflection performs worse than the vanilla agent". In the vanilla condition AGENTS.md is in context but
nothing enforces it, so about one patch in three broke a documented constraint *(derived)*. "all of ContextCov's
residual violations were limited to source-level checks and the process and architectural violations were fully
eliminated by deterministic feedback."

**Correctness (§4.4).** "ContextCov resolves 57.3% of instances compared to 53.0% (vanilla) and 52.3% (LLM
Reflection)", McNemar p < 0.05.

**Mechanism claimed (abstract and §2).** "agents frequently violate documented constraints due to context window
saturation or conflicting local context". Architectural violations "occur when the agent optimizes for local task
completion instead of global architectural constraints." These are illustrative examples, not measurements.

### 1.6 Descriptive studies (what developers put in the files; no outcome measurement)

**Chatlatanagulchai et al., "On the Use of Agentic Coding Manifests"**, arXiv 2509.14744 v1 (18 Sep 2025).

- Sample: 253 CLAUDE.md files from 242 repositories.
- Table 1 prevalence:

  | Category | Share of files |
  |---|---|
  | Build and Run | 77.1 % |
  | Implementation Details | 71.9 % |
  | Architecture | 64.8 % |
  | Testing | 60.5 % |
  | System Overview | 48.2 % |
  | Performance | 12.7 % |
  | Security | 8.7 % |

- The authors list measuring impact as future work: "controlled experiments where agents are tasked with identical
  coding challenges, but with varying qualities or completeness of agentic coding manifests."

**Chatlatanagulchai et al., "Agent READMEs: An Empirical Study of Context Files for Agentic Coding"**, arXiv 2511.12884
v2 (9 Aug 2026).

- Scope: 2,303 files from 1,925 repositories (Claude Code, Codex, Copilot).
- Content: "test procedures (75.9%), implementation details (70.8%), and architecture (68.1%) … security (14.8%) and
  performance (14.5%) are rarely specified."
- Rule case study (§4.3, 4-space indentation, two repositories). In rsyslog with Claude Code, the AI-commit violation
  rate went from "60.82%" before the rule to "11.03%" after. In lotgd with Copilot it went from "20.17%" to "7.57%".
  The authors add: "two cases cannot establish causality".
- "context debt": Claude Code files have a "median Flesch reading ease (FRE) score of 42.39".

**Mohsenimofidi et al., "Context Engineering for AI Agents in Open-Source Software"**, arXiv 2510.21413 v4 (5 Feb 2026).

- Adoption: "Only 466 (5%) of the repositories that we scanned had already adopted at least one of the formats".
- Maintenance: of 155 AGENTS.md files, "77 (50%) of them had not been changed".
- Styles found include an "explanatory" one, which states the reason for a rule: "Avoid hard-coded waits to prevent
  timing issues in CI environments."
- The effect of style on agents was not measured.

## 2. Architecture, invariants, design rationale and specifications

### 2.1 What agents do when not told

**"Architecture as Capability Equalizer for Coding Agents"**, arXiv 2608.21747 v1 (22 Aug 2026).

- Scope: one TypeScript reference system, 6 models from 3 vendors, 90 trials, scored by an LLM judge plus automated
  checks.
- Baseline (§VII-A, Table X) used Sonnet 4.6 with 3 trials. The "requirements-only prompt" kept the features, routes
  and fields but gave "zero architectural guidance". The judge scored:

  | Measure | No architecture | Prose architecture |
  |---|---|---|
  | Overall | 5.08 | 8.42 |
  | Architectural adherence | 3.00 | 7.67 |
  | Constraint compliance | 3.00 | 8.00 |
  | Route coverage | 100 % | 100 % |

- Quote: "the agent builds a functionally complete system (100% route coverage, working demo) but defaults to a flat
  handler-and-shared-store pattern … The agent satisfies every functional requirement but invents no architecture."
- Caveat: the score measures adherence to an architecture the baseline agent never saw, so a low score is partly true
  by construction *(inference)*. n = 3.
- Format effect (abstract): on frontier models "format barely matters (quality spread 0.17–0.92)". On weaker models
  the spread is "0.83–2.42", and "TypeScript contracts triple API route coverage for the weakest model (33%→100%)".
- The automated checks do not cover design rationale: "Unchecked elements include design rationale".

**"Beyond Resolution Rates: Behavioral Drivers of Coding Agent Success and Failure"**, arXiv 2604.02547 v1 (2 Apr 2026).

- Scope: 9,374 trajectories from 19 agents (14 LLMs) on 500 tasks.
- The 12 never-solved tasks need simple patches. "In 10 of 12 tasks, the failure traces back to architectural judgment:
  the agent patches the symptom (the caller, the consumer, the display layer)".
- The authors conclude agents "may need explicit mechanisms for reasoning about component boundaries, ownership, and the
  direction of causal dependencies".
- Agents "that gather context before editing … succeed more often" (ρ = +0.68).
- The study does not test giving agents design documents.

**"Quantitative Analysis of Technical Debt and Pattern …"**, arXiv 2512.04273 v1 (3 Dec 2025).

- Scope: a pilot with one Hexagonal-Architecture microservice and three models.
- Result: "0% violation rate for GPT-5.1 … Llama 3 demonstrated an 80% Architectural Violation Rate". The constraints
  were stated in the prompt.

**"AI-Generated Smells: An Analysis of Code and Architecture in LLM- and Agent-Driven Development"**, arXiv 2605.02741
v1 (4 May 2026). Python, measured with PyExamine. More detailed requirements did not reduce architectural smells:
"the specificity of requirements (Stage) had no statistical impact on any smell category (p>0.8)". Code volume did
predict them: "near-perfect correlation between Total Lines of Code and architectural smells (ρ=0.94)".

### 2.2 What happens when constraints are written

- **Compliance is partial.** ContextCov (§1.5): 67.0 % of patches were clean with AGENTS.md alone, and 88.3 % with
  executable checks.
- **Required constraints cost success.** Source: "Constraint Decay: The Fragility of LLM Agents in Backend Code
  Generation", arXiv 2605.06445 v2 (18 Sep 2026).
  - Scope: one OpenAPI contract (RealWorld Conduit), 80 greenfield and 20 feature tasks, 8 Python and Node frameworks,
    Mini-SWE-Agent and OpenHands, 8 models from Devstral-Small to GPT-5.4.
  - Constraints were layered: Clean Architecture, then a database engine, then an ORM.
  - Size of the drop: the abstract says "27.28 points on average in assertion pass rates". §5.1 says "27.48 percentage
    points" for the nine capable configurations; the paper is internally inconsistent here.
  - Per constraint: "Specifying a database engine … is by far the most impactful constraint. Clean architecture also
    adds a significant penalty". "for GPT-5.2, the ORM constraint even reduces ambiguity".
  - Even the best fully constrained run "reaches 78.6% A% but only 8.3% pass@1".
  - Feature tasks in repositories that already embed these constraints: "only GPT-5.2 exceeds 50% pass@1".
  - This measures the difficulty of *satisfying* real constraints, not the harm of *documenting* them. A constraint
    that is not actually required is pure cost; a required one has to be stated or it will not be met *(inference
    from 2.1 and 2.2)*.
- **Explicit requirements still get dropped.** Source: Naresh Jain, "Are Harnesses Worth the Cost?",
  martinfowler.com, 13 Oct 2026.
  - Scope: one API service, Codex, 10 runs per condition. The author founded Specmatic, the tool used for the harness.
  - With a cost-optimised model the agent "succeeded in only 3 of 10 unharnessed runs and all 10 with the harness".
  - With the frontier model both conditions passed all 178 tests in 10 of 10 runs, but the harness "used about 10.5
    times as many tokens, took nearly 3 times as long, and cost about 7 times more".
  - On the failures: "The behaviors behind these failures were specified in the supplied requirements … A requirement
    can be explicit in the brief and still lose influence during implementation."

### 2.3 Behaviour requirements (what the change must do)

**Vijayvargiya et al., "Interactive Agents to Overcome Ambiguity in Software Engineering" (Ambig-SWE)**, arXiv 2502.13069
v3 (21 Feb 2026). Built on SWE-bench Verified with underspecified issues.

- Abstract: "when models interact for underspecified inputs, they effectively obtain vital information from the user
  leading to significant improvements in performance, up to 74% over the non-interactive settings".
- Interaction lets Claude Sonnet 3.5 and Haiku 3.5 "recover up to 80% of the performance in the Full setting", and
  Sonnet 4 reaches 89 %.
- Two kinds of information are distinguished. "Informational" means expected behaviour. "Navigational" means file
  locations, which "can be considered redundant information as it can be recovered from the codebase".
- Resolve rate with and without navigational information (Table 1). These are observational: the model chose whether
  to ask.

  | Model | Without | With |
  |---|---|---|
  | Claude Sonnet 4 | 60.82 % | 67.24 % |
  | Qwen 3 Coder | 55.43 % | 52.38 % |
  | Claude Sonnet 3.5 | 37.94 % | 59.52 % |

- The authors' reading: "recent models like Claude Sonnet 4 and Qwen 3 Coder show lower performance boosts with this
  information."

**Tufano et al., "Grounding AI Agents in Contracts: An Empirical Evaluation of Spec-Driven Test Generation"**, arXiv
2608.17177 v2 (21 Aug 2026), SpecOps 2026 workshop. The agent first documents pre-conditions, post-conditions and
undefined behaviours. On production bugs at Google this gives "a 9.8 percentage points (p = 0.0352) improvement in bug
detection rate and a 2.5 percentage point (p = 0.0034) improvement in branch coverage". The specification here is
agent-written, not human-supplied.

**Benchmarks that always supply design documents.** DevBench (arXiv 2403.08604 v3) gives models "the PRD, UML diagrams,
and architecture design" for implementation (§3), but has no condition without them. It is therefore no evidence about
their effect. ProjectEval was **not read**.

### 2.4 Design rationale

- **LLMs reconstruct rationale poorly.** Source: "Using LLMs in Generating Design Rationale for Software Architecture
  Decisions", arXiv 2504.20781 v3 (9 Dec 2025).
  - Scope: 100 architecture problems from Stack Overflow and GitHub; gpt-3.5, gpt-4-0613, llama3-8B, mistral-7B and
    gemini-1.0-pro. These are old models.
  - "the Precision of LLM-generated DR … ranges from 0.267 to 0.278, Recall from 0.627 to 0.715".
  - Most extra arguments were judged acceptable: "64.45% to 69.42% of the arguments of DR not mentioned by human experts
    are also helpful … 1.59% to 3.24% of the arguments are potentially misleading."
  - So the reasons an LLM produces are mostly plausible but mostly **not the ones the team actually had** *(inference
    from precision ≈ 0.27)*.
- **Rationale fed to repair models.** Source: DRMiner, arXiv 2405.19623 v1 (30 May 2024).
  - Scope: 61 Flink fixes; CodeLlama, GPT-3.5 and GPT-4.
  - Full-match repairs rose from 1 to 11, 11 and 19 with mined rationale, and to 14, 14 and 21 with expert rationale
    (Table IV).
  - The rationale comes from the same issue discussion as the fix, so it may leak the solution *(inference)*. This is
    weak evidence.
- **Vendor claim, no data.** Anthropic's prompting guide (platform.claude.com, "Add context to improve performance"):
  "Providing context or motivation behind your instructions, such as explaining to Claude why such behavior is
  important, can give Claude more information about your goals and help it deliver more targeted responses." It adds:
  "Claude can generalize from the explanation."
- **No controlled study found** that isolates the effect of written rationale (ADRs, "why" text) on a coding agent's
  task outcomes. **Not verified.**

### 2.5 Cited but not read (not verified)

- CodeSpec (arXiv 2607.26777), as cited by 2608.21747: "71.8% pass rate versus 43.8% for textual specifications".
- BaxBench, as cited there: "+5.8% to +9.6% pass@1 with OpenAPI".
- Bogner et al., ICSA 2024, as cited there: "LLMs produce tightly coupled code without explicit architecture guidance".
- arXiv 2602.00180's reported "~50 %" error reduction from specifications, which I saw only in a secondary summary.

## 3. Long-context limits

**Liu et al., "Lost in the Middle: How Language Models Use Long Contexts"**, TACL 12 (2024), 2024.tacl-1.9 PDF.

- Scope: multi-document QA and key-value retrieval with 2023 models (GPT-3.5-Turbo, Claude-1.3, MPT-30B-Instruct,
  LongChat-13B and others). These are not agents.
- "performance is often highest when relevant information occurs at the beginning or end of the input context, and
  significantly degrades when models must access relevant information in the middle of long contexts, even for
  explicitly long-context models."
- "GPT-3.5-Turbo's multi-document QA performance can drop by more than 20%—in the worst case, performance in 20- and
  30-document settings is lower than performance without any input documents (i.e., closed-book performance; 56.1%)."
- "using 50 documents instead of 20 retrieved documents only marginally improves performance (∼1.5% for GPT-3.5-Turbo
  and ∼1% for claude-1.3)."

**Hong, Troynikov, Huber, "Context Rot: How Increasing Input Tokens Impacts LLM Performance"**, Chroma technical report,
14 July 2025.

- Scope: 18 LLMs including GPT-4.1, Claude 4, Gemini 2.5 and Qwen3. The tasks are deliberately simple: NIAH variants,
  LongMemEval and repeated words.
- "Across all experiments, model performance consistently degrades with increasing input length."
- "Lower similarity needle-question pairs increases the rate of performance degradation."
- "the impact of distractors and their non-uniformity amplifies as input length grows".
- "models perform better on shuffled haystacks than on logically structured ones".
- LongMemEval: focused prompts "average to ~300 tokens", full prompts "~113k tokens". "Across all models, we see
  significantly higher performance on focused prompts compared to full prompts."
- Conclusion: "Where and how information is presented in a model's context strongly influences task performance".

**Counterpoint inside a context file.** McMillan (§1.4) found no detectable position effect for a rule placed anywhere
from line 2 to line 250 of a CLAUDE.md, at Sonnet 4.6 scale. The largest contrast was −5.9 pp, not significant. The
U-shape from 2023 QA tasks was not reproduced at CLAUDE.md sizes.

## 4. Vendor guidance (primary, fetched 2026-11-16)

**Anthropic, "Effective context engineering for AI agents"** (29 Sep 2025).

- On budget: "good context engineering means finding the smallest possible set of high-signal tokens that maximize the
  likelihood of some desired outcome."
- On sufficiency: "(Note that minimal does not necessarily mean short; you still need to give the agent sufficient
  information up front to ensure it adheres to the desired behavior.)"
- On loading: "Claude Code is an agent that employs this hybrid model: CLAUDE.md files are naively dropped into context
  up front, while primitives like glob and grep allow it to navigate its environment and retrieve files just-in-time".
- On edge cases: "teams will often stuff a laundry list of edge cases into a prompt … We do not recommend this."
- On attention: "LLMs have an 'attention budget' … Every new token introduced depletes this budget by some amount".

**Claude Code memory documentation** (code.claude.com/docs/en/memory).

- "Claude treats them as context, not enforced configuration. … The more specific and concise your instructions, the
  more consistently Claude follows them."
- Content: "add instructions that apply to anyone working on the project: build and test commands, coding standards,
  architectural decisions, naming conventions, and common workflows."
- Scope: "Keep it to facts Claude should hold in every session: build commands, conventions, project layout, 'always do
  X' rules."
- "Size: target under 200 lines per CLAUDE.md file. Longer files consume more context and reduce adherence." This is a
  claim; McMillan found no detectable size effect for one rule between 25 and 500 lines.
- "Consistency: if two instructions contradict each other, Claude may pick one arbitrarily."
- For rules that must always run, use hooks: "Hooks execute as shell commands at fixed lifecycle events and apply
  regardless of what Claude decides to do."
- Auto memory: "Claude skips anything it can derive from the codebase, such as architecture, file paths, or debugging
  fixes."

**Claude Code best practices** (code.claude.com/docs/en/best-practices).

- "Only write down what Claude can't find by reading the repo, or what it would otherwise spend time rediscovering every
  session."
- What it cannot find: "the information that was never in the repo: A decision your team made in a meeting · A deploy
  process that lives in one person's head · The environment variable your integration tests need".
- Test before writing: "Could it find this by reading the code? … Would it actually go and look? If both are yes, leave
  it out."
- On length: "every line in it takes a little of Claude's attention on *every* task, whether it's relevant or not."
- Keep: "Places where the code is misleading" and "Decisions that aren't in the repo: which error helper the team
  settled on, how deploys work, what needs a migration review".
- Retired advice (table): "Describe your architecture and file layout in CLAUDE.md | Claude reads the repo itself. Only
  write down what isn't in there."
- Enforcement: "A line like `Always typecheck before you finish` in this file works most of the time, not every time."
- Tension between the two pages: the memory page still lists "architectural decisions". They reconcile as architecture
  that is *derivable* (leave out) versus *decisions not in the repo* (keep) *(inference)*.

**OpenAI Codex.**

- AGENTS.md guide (developers.openai.com/codex/guides/agents-md): Codex "stops adding files once the combined size
  reaches the limit defined by project_doc_max_bytes (32 KiB by default)". For review rules: "Keep rules concise,
  explain the behavior to flag and any safe path or exception, and reserve formatting and lint checks for CI."
- Best practices (developers.openai.com/codex/learn/best-practices, which redirects to learn.chatgpt.com/guides/best-practices):
  - "A good AGENTS.md covers: repo layout and important directories · How to run the project · Build, test, and lint
    commands · Engineering conventions and PR expectations · Constraints and do-not rules · What done means and how to
    verify work".
  - "A short, accurate AGENTS.md is more useful than a long file full of vague rules. Start with the basics, then add
    new rules only after you notice repeated mistakes."
  - "If AGENTS.md starts getting too large, keep the main file concise and reference task-specific markdown files for
    things like planning, code review, or architecture."
- "Harness engineering: leveraging Codex in an agent-first world" (openai.com, 11 Feb 2026): the fetch returned HTTP
  403. Its content (a ~100-line AGENTS.md used as a map, with docs/ as the system of record) is **not verified**.

**agents.md** (site).

- "Think of AGENTS.md as a README for agents".
- It holds "build steps, tests, and conventions that might clutter a README".
- "Popular choices: Project overview · Build and test commands · Code style guidelines · Testing instructions · Security
  considerations".
- "anything you'd tell a new teammate belongs here too".
- "used by over 60k open-source projects".
- The site gives no size guidance and no evidence.

## 5. Spec-driven development critiques

**Birgitta Böckeler, "Understanding Spec-Driven-Development: Kiro, spec-kit, and Tessl"**, martinfowler.com, 15 Oct 2025.

Scope: personal trials in September 2025 on small tasks (one bug, one 3–5-point feature). There are no measurements.

- **Levels.** "Spec-first … Spec-anchored: The spec is kept even after the task is complete, to continue using it for
  evolution and maintenance of the respective feature. Spec-as-source …"
- **On spec-kit.** "It makes me think that spec-kit is still what I would call spec-first only, not spec-anchored over
  time."
- **Ignored instructions.** "Even with all of these files and templates and prompts and workflows and checklists, I
  frequently saw the agent ultimately not follow all the instructions." For example: "the agent ignored the notes that
  these were descriptions of existing classes, it just took them as a new specification and generated them all over
  again, creating duplicates."
- **Over-followed instructions.** "I also saw the agent go way overboard because it was too eagerly following
  instructions (e.g. one of the constitution articles)."
- **Review burden.**
  - "spec-kit created a LOT of markdown files for me to review. They were repetitive, both with each other, and with
    the code that already existed."
  - "To be honest, I'd rather review code than all these markdown files."
  - On Kiro, a small bug became "4 'user stories' with a total of 16 acceptance criteria".
- **Functional vs. technical spec.** "I frequently got confused when to stay on the functional level, and when it was
  time to add technical details."
- **Memory bank vs. spec.** "These files are relevant across all AI coding sessions in the codebase, whereas specs only
  relevant to the tasks that actually create or change that particular functionality."
- **Risk.** "I wonder if spec-as-source, and even spec-anchoring, might end up with the downsides of both MDD and LLMs:
  Inflexibility and non-determinism." She asks whether this is "Verschlimmbesserung".

**Measured spec-driven development studies.**

- The synthesis by Diaz et al., arXiv 2609.00252 (31 Aug 2026), draws "predominantly on gray literature … because
  peer-reviewed evidence … [is] not yet established". It is presented "as a first step … rather than a validated
  theory".
- The measured pieces I found are the spec-driven test-generation study (§2.3) and Jain's harness experiment (§2.2).
- No controlled study of Kiro, spec-kit or Tessl outcomes was found **(not verified that none exists)**.

## 6. Knowledge kind → measured effect on agents

| Knowledge kind | Measured effect when present (+ benefit, − harm, 0 none) | Effect when absent | Evidence strength |
|---|---|---|---|
| **Build / test / tooling commands** | + Followed: uv 1.6 vs <0.01 uses per task; repo tools 2.5 vs <0.05 (Gloaguen §4.3). + A slow-suite warning cut blind full-suite runs from 3.67 to 1.67 and wall time by ~24 % (Khatri §4.2; exploratory, n = 5, one repository). − More tests and cost: removing the testing section cut cost from $0.4715 to $0.3730 (p = 0.023) and from $0.3272 to $0.2756 (p = 0.0035). 0 No significant accuracy change (Gloaguen Table 7). | Agents find standard Python tooling from parametric knowledge (Gloaguen §5, hypothesis). With no docs at all, generated files gave +2.7 % (App. B). | **Moderate**: 438 tasks × 4 agents, Python only |
| **Architecture map / repository overview** | 0 Did not shorten steps to the relevant file (Gloaguen §4.3). 0 Removing it gave −5.8 pp on CTXbench (p = 0.15) and −0.2 pp on SWE-bench (n.s.) (Table 7). + Files that included structure were associated with −28.64 % runtime and −16.58 % output tokens, correctness unmeasured (Lulla). ± File paths helped weaker models; for strong ones the gain was smaller or negative (Ambig-SWE Table 1, observational). | Agents read the repository themselves; Anthropic retired "Describe your architecture and file layout" (best practices). It helps only when no other documentation exists (+2.7 %). | **Moderate** for "no success gain in documented Python repos"; **weak/mixed** on efficiency |
| **Module boundaries / invariants / architectural constraints** | + Prose architecture raised a judge score from 5.08 to 8.42 for a new system (Equalizer §VII-A; n = 3, one system, LLM judge). − Written alone, constraints are partly ignored: 67.0 % of patches clean; deterministic checks give 88.3 % and +4.3 pp resolution (ContextCov). − Required structural constraints cost ~27 pp of assertion pass rate (Constraint Decay). 0 More detailed requirements had no effect on architectural smells (p > 0.8) (AI-Smells). | The agent "invents no architecture" (Equalizer). The never-solved simple tasks fail on wrong-layer fixes, 10 of 12 (Beyond Resolution Rates). | **Moderate** that prose alone is not reliably obeyed and that checks help; **weak** on the size of the benefit of stating architecture |
| **Technology / implementation decisions with rationale** | + Vendor claim: "Claude can generalize from the explanation" (no data). + Mined rationale raised exact repairs from 1 to 11–19 of 61 (DRMiner; old models, likely leakage). Gloaguen recommends files for "non-standard coding practices"; Anthropic recommends "Decisions that aren't in the repo". No controlled agent study isolates rationale text. | An LLM's rationale matches the team's actual rationale with precision 0.267–0.278 (2504.20781). Decisions made outside the repo cannot be recovered from the code (vendor statement). | **Weak / indirect**; the agent-outcome effect is **not verified** |
| **Product requirements / behaviour** | + Behaviour information obtained through interaction improves resolution by up to 74 % on underspecified SWE-bench Verified tasks (Ambig-SWE). + Executable contracts plus examples took a cost-optimised model from 3/10 to 10/10; a frontier model was 10/10 either way at 10.5× tokens (Jain; one service, vendor-affiliated author). + Agent-written pre- and post-conditions gave +9.8 pp bug detection (Tufano). − Spec tools' agents both ignored and over-followed specs, and the specs were verbose to review (Böckeler, qualitative). | Resolution drops on underspecified issues; models "struggle to distinguish between well-specified and underspecified instructions" (Ambig-SWE abstract). Agents pick the wrong behaviour pattern, e.g. reactive retry instead of proactive refresh (Khatri task 907). Even explicit requirements suffer "attention lapse" (Jain). | **Moderate** that missing behaviour detail lowers success; **weak** on how much prose specs help without executable checks |
| **Coding conventions** | + Followed: indentation violations fell from 60.82 % to 11.03 % and from 20.17 % to 7.57 % (Agent READMEs; 2 repos, no causality). + A trivial rule went from 0 % compliance without the file to 60–68 % with it (McMillan). − Compliance decays within a session (OR 0.944 per function). − Residual violations remain source-level (ContextCov). | Agents imitate local or pretraining patterns (ContextCov §2.2, illustrative); the zero baseline in McMillan. | **Moderate** |
| *(cross-cutting)* **Volume of always-loaded text** | − +19–23 % cost per file (Gloaguen). 0 Length showed no correlation with success (Gloaguen App. B), and size 25–500 lines had no detectable effect on one rule (McMillan; BF10 0.096). − Long, irrelevant inputs degrade retrieval and reasoning: ~300 vs ~113k tokens on LongMemEval; a mid-context drop of "more than 20%" on 2023 models (Context Rot; Lost in the Middle; non-agentic). − Contradictions make Claude pick "arbitrarily" (vendor). | n/a | **Strong** for long-input degradation in QA; **moderate** for cost; **weak** for agent success at today's file sizes |

Scope reminder for every row: the agent studies use Python (Gloaguen, Khatri, ContextCov), TypeScript (McMillan,
Equalizer) or Python/Node backends (Constraint Decay). Tasks are mostly small GitHub-issue fixes or a single greenfield
service, and models date from 2025–2026. None of the studies covers multi-month maintenance of a product
specification, which is emberdeck's use case.
