The “home” could be a place, a shared memory, a way to retrieve evidence, or a process that preserves conclusions. Those lead to different designs.

Emberdeck already has part of this: [project.md](/home/revil/projects/zipbul/emberdeck/docs/project.md) directs writers to cite discussion records outside the bundle and explicitly leaves their future location open. The existing [v16 discussion record](/home/revil/projects/zipbul/emberdeck/research/2026-12-08-item-context-v16/record.md) preserves decisions, rejected alternatives, measurements, and reversals. The unresolved problem extends beyond recording discussions to finding the relevant history and keeping it shared.

A few tensions affect every design:

- **“Never irrelevant” needs a boundary.** A system can guarantee traversal only along declared relationships. It cannot generally guarantee that those relationships capture everything relevant and nothing irrelevant. Discovery sometimes requires inspecting a candidate before knowing whether it matters.
- **Remembering rejection should permit reconsideration.** “Dropped because of constraint X” carries more useful memory than “rejected.” When X changes, reopening can be informed rather than repetitive.
- **Shared history and simultaneous agreement differ.** Offline repository copies can converge on the same record later. Seeing every new conclusion immediately requires connectivity or restricting offline work.
- **Historical discussion and current authority differ.** Preserving an agent’s proposal must not make it a product requirement. Preserving an old decision must not silently keep it authoritative after replacement.
- **A product’s history can exceed its specification’s scope.** Business strategy, implementation experiments, and organizational disagreements may explain a product requirement without belonging in the specification itself.

Here are 50 distinct ideas. They cover different dimensions, can be combined, and are not ordered by preference.

1. **Formalize the existing repository archive.**  
   Keep discussions outside `docs/`, but give each record an identity, scope, participants, evidence, outcomes, and references to affected items. Documents cite exact records or passages. **Gain:** preserves the existing separation and shares history through normal repository exchange. **Cost or risk:** folder conventions alone cannot ensure retrieval, and unpublished work remains invisible to other copies.

2. **Make discussion records a separate class inside the bundle.**  
   Let the bundle contain both specifications and historical records, with explicitly different rules for authority and traversal. **Gain:** an exported bundle can carry its own provenance. **Cost or risk:** validation, trust, and navigation become more complicated; ordinary specification traversal could accidentally pull in extensive history unless the distinction is enforced.

3. **Keep a discussion companion beside each document.**  
   Each feature or domain document has an adjacent record of its questions, evidence, and decisions. An agent encounters it through the document it is already using. **Gain:** local discoverability and straightforward ownership. **Cost or risk:** discussions often predate documents or span several domains; splitting, moving, and merging documents can fragment their history.

4. **Organize around questions rather than documents.**  
   Each enduring question gets a case file: “Who may change this?”, “What happens offline?”, or “Why retain this information?” Documents link to the questions they answer. **Gain:** discussions survive changes to the specification tree and can connect several products or business capabilities. **Cost or risk:** people must recognize when differently worded questions are actually the same question.

5. **Use a deliberation issue tracker.**  
   Treat a discussion as an issue containing proposals, evidence, objections, and a closing disposition. Specification items cite the issue and the particular conclusion. **Gain:** familiar asynchronous participation, visible unresolved work, and explicit closure. **Cost or risk:** long comment threads remain noisy; closed issues may contain several contradictory positions, so closure needs a precise statement.

6. **Leave conversations where they happen and publish records from them.**  
   People continue using chat, meetings, email, or agent sessions. A capture mechanism publishes durable excerpts and conclusions to a shared archive. **Gain:** little disruption to how people collaborate. **Cost or risk:** capture can miss private conversations, lose context, or misattribute a conclusion; links to the original medium may later become inaccessible.

7. **Use a shared live notebook.**  
   A collaborative notebook holds evolving questions, evidence, and discussion, with preserved revisions and stable citations to particular versions. **Gain:** accessible participation for people who do not work in repositories, including future business users. **Cost or risk:** continuously edited prose can obscure who said what and when; repository copies need an explicit relationship to notebook versions.

8. **Create a separate product-memory repository.**  
   Store discussion history independently of implementation repositories and specification bundles. Each consuming repository records which memory revision it uses. **Gain:** several repositories can share one product history, and reorganizing code does not relocate the discussions. **Cost or risk:** coordinating revisions across repositories becomes work; pinning preserves reproducibility but can hide newer conclusions.

9. **Offer a central discussion service.**  
   Give records stable identifiers resolved through a shared service, with a browser interface for people and a retrieval interface for agents. **Gain:** everyone connected sees one published history, with search and access controls independent of Git. **Cost or risk:** availability, hosting, authentication, migration, and offline access become part of the product.

10. **Use locally writable, replicated memory.**  
    Every participant keeps a local discussion database and exchanges changes when connected. Contributions retain their identities and attribution. **Gain:** offline work and independence from one server. **Cost or risk:** merging text or events does not resolve contradictory decisions; the system must preserve disagreement rather than mistake successful synchronization for consensus.

11. **Federate several discussion homes.**  
    Teams or organizations retain their own archives, while a common resolver follows authorized references across them. **Gain:** supports collaborations where no single repository or organization owns all the evidence. **Cost or risk:** permissions, unavailable sources, identity, and synchronization become visible in everyday use; “everyone sees the same record” may need a narrower meaning.

12. **Make publication an append-only event history.**  
    Record proposals, withdrawals, decisions, corrections, and supersessions as events. Derive the current view from those events. **Gain:** a conclusion cannot be silently rewritten, and the sequence of changing positions remains inspectable. **Cost or risk:** reading requires a useful projection; correcting mistakes and removing sensitive content are harder than editing a document.

13. **Represent discussion as an argument graph.**  
    Model questions, options, claims, supporting evidence, objections, and outcomes as separately addressable nodes. Retrieve only the paths relevant to a task. **Gain:** an agent can inspect why one option lost without reading the whole meeting. **Cost or risk:** creating accurate relationships takes effort, and a tidy graph can conceal ambiguity in the original conversation.

14. **Maintain a decision ledger.**  
    Each concluded choice records its question, scope, decision-maker, alternatives, reasons, evidence, and current status. Full conversations remain attached sources. **Gain:** compact, directly citable institutional memory. **Cost or risk:** unresolved exploration and ideas abandoned before a formal choice can disappear unless separately represented.

15. **Maintain a catalog specifically for dropped ideas.**  
    Give rejected, withdrawn, deferred, superseded, and abandoned options their own searchable entries. Record why each stopped and what would justify reconsideration. **Gain:** directly addresses unknowingly repeating old discussions, including ideas that never produced a document. **Cost or risk:** superficial similarity can cause a new idea to be mistaken for an old rejection.

16. **Record the boundaries of each conclusion.**  
    Express a conclusion as applying under particular circumstances: product version, audience, operating model, scale, jurisdiction, or other relevant conditions. **Gain:** an agent can distinguish “already rejected here” from “previously rejected elsewhere.” **Cost or risk:** conditions can become elaborate, and unrecorded assumptions still leave misleading apparent certainty.

17. **Make assumptions independently addressable.**  
    Discussions refer to shared assumptions such as “operators always have connectivity.” Decisions record which assumptions they depend on. **Gain:** changed circumstances can identify exactly which conclusions deserve reconsideration, across many documents. **Cost or risk:** assumption maintenance becomes its own discipline; vague assumptions can connect almost everything and recreate excessive traversal.

18. **Build an evidence library.**  
    Preserve observations, interview excerpts, measurements, experiments, and source snapshots independently of discussions. Conclusions cite the precise evidence they used. **Gain:** evidence can be reused and challenged without repeating the discussion, and source changes need not erase the historical basis. **Cost or risk:** storage, rights, confidentiality, and distinguishing observation from interpretation require care.

19. **Preserve stakeholder positions separately from outcomes.**  
    Record what each participant wanted, feared, proposed, and accepted, alongside the resulting choice. **Gain:** explains tradeoffs and preserves minority concerns that a consensus summary might erase. **Cost or risk:** attribution can discourage candor; a historical position can be unfairly treated as someone’s current belief.

20. **Organize around experiments.**  
    For uncertain questions, record competing hypotheses, the investigation undertaken, its result, and the resulting disposition. Documents cite the experiment that informed them. **Gain:** prevents repeated investigations and distinguishes measured evidence from preference. **Cost or risk:** many product choices are value judgments; forcing them into experiments can manufacture a false sense of objectivity.

21. **Preserve alternative product worlds.**  
    Keep coherent scenarios showing what the product would look like under competing choices, with links to the discussion that compared them. **Gain:** preserves interactions between decisions that isolated records lose. **Cost or risk:** scenarios become stale and expensive to maintain; agents must clearly distinguish an explored world from the adopted specification.

22. **Use a journey or capability map as the discussion surface.**  
    Attach conversations to customer journeys, operational activities, capabilities, actors, or outcomes. Documents link to the relevant parts of the map. **Gain:** gives nontechnical participants a meaningful entry point and can extend naturally toward business architecture. **Cost or risk:** maps introduce another model to maintain, and important concerns often cross several map regions.

23. **Preserve demonstrations and executable evidence.**  
    Attach a prototype, simulation, test case, or reproducible measurement to the discussion. Record the environment in which its result informed the choice. **Gain:** future participants can inspect or repeat the actual observation. **Cost or risk:** environments decay; a demonstration of feasibility can be mistaken for evidence of desirability or for a binding requirement.

24. **Track the ancestry of ideas.**  
    Connect proposals through relations such as “refines,” “combines,” “narrows,” or “revives.” Record what changed between a rejected proposal and its descendant. **Gain:** recognizes that ideas evolve rather than merely recur, allowing productive reuse of previously discarded material. **Cost or risk:** ancestry is sometimes subjective, and excessive linking can make a simple proposal cumbersome.

25. **Give historical links distinct traversal meanings.**  
    Distinguish “required to understand this requirement,” “explains its origin,” “provides evidence,” and “records an alternative.” A task follows the relevant kinds. **Gain:** a document can expose its history without making all history part of every implementation task. **Cost or risk:** misclassified relationships either hide necessary context or pull irrelevant material into the task.

26. **Address passages rather than whole files.**  
    Give each question, conclusion, evidence excerpt, or discussion segment a stable identifier. Resolve a citation to that unit with enough surrounding context to interpret it. **Gain:** a relevant paragraph does not require loading an unrelated meeting transcript. **Cost or risk:** stable identity through edits and splits needs machinery; overly narrow excerpts can distort meaning.

27. **Publish a small provenance receipt with each document item.**  
    The receipt names the originating question, adopted conclusion, relevant rejected alternatives, and source locations. Full history is available on expansion. **Gain:** provides enough historical orientation for many tasks without opening the archive. **Cost or risk:** receipts duplicate some information and can drift unless derived from or checked against their sources.

28. **Construct context for a declared task.**  
    An agent supplies its task, target items, and whether it is implementing, revising, investigating, or auditing. A retrieval tool returns an explicit selection of records and explains each inclusion. **Gain:** relevance becomes task-dependent rather than a property of a folder. **Cost or risk:** the selector can misunderstand the task or omit a connection; its selection needs to remain inspectable.

29. **Search for semantic precedents before exploring an idea.**  
    Compare a proposed question or option with prior discussions even when the wording differs. Return possible precedents with reasons for the match. **Gain:** catches rediscovery through paraphrase and different terminology. **Cost or risk:** similarity is fallible; it can miss a precedent or make a distinct proposal look settled. It cannot support an absolute guarantee.

30. **Maintain a vocabulary of historical names and aliases.**  
    Connect former feature names, stakeholder language, abbreviations, and synonyms to shared concepts. Use those connections when locating discussion history. **Gain:** deterministic retrieval can survive renaming and varied language. **Cost or risk:** vocabulary requires maintenance, and concepts sometimes split or change meaning rather than simply acquire another name.

31. **Separate the discovery index from the archive.**  
    Publish compact entries containing a question, scope, disposition, and relevance cues. Agents inspect the index and open only selected records. **Gain:** avoids reading full discussions merely to determine whether they matter. **Cost or risk:** summaries can conceal useful connections; under a literal interpretation, even inspecting unrelated index entries may violate “never irrelevant.”

32. **Offer several levels of historical detail.**  
    Present a conclusion first, then its reasons, then the argument, and finally the original evidence or transcript. Each level links downward. **Gain:** lets people and agents stop when they have enough context while retaining depth for disputes and audits. **Cost or risk:** summaries can introduce errors or omit dissent; correspondence between levels needs checking.

33. **Use a dedicated retrieval agent or librarian role.**  
    One role searches broadly and returns cited evidence to the agent doing the task. The working agent receives a focused record. **Gain:** separates discovery work from execution and can adapt to messy archives. **Cost or risk:** irrelevant material is still read somewhere, so this satisfies a narrower interpretation of the owner’s goal; omissions and interpretation become another dependency.

34. **Deliver history when an action makes it relevant.**  
    When someone proposes an option, changes an assumption, or edits a related document, surface matching prior discussions automatically. **Gain:** memory reaches participants at the moment it can prevent repeated work. **Cost or risk:** excessive notifications become noise, and missed triggers create an unwarranted sense that no precedent exists.

35. **Expose only an explicit task-specific record set.**  
    Give an agent access to a bounded collection of specification items and historical records, with an explicit mechanism to request expansion. **Gain:** mechanically prevents wandering through unrelated files within that interface. **Cost or risk:** selecting the collection remains a relevance problem; strict boundaries can conceal a cross-domain consequence the agent should discover.

36. **Publish versioned memory snapshots.**  
    Associate a repository revision or release with a named snapshot of the shared discussion record. Everyone working on that revision can resolve identical citations. **Gain:** reproducible context across copies and clear answers to “what was known then?” **Cost or risk:** reproducibility differs from freshness; new decisions require a visible mechanism for adoption or notification.

37. **Make reconsideration a recorded transition.**  
    Reopening a dropped idea creates a short record identifying the earlier disposition and what changed: new evidence, changed constraints, different scope, or a disputed premise. **Gain:** repeated discussion becomes conscious and cumulative. **Cost or risk:** procedural friction can discourage legitimate challenges, especially if participants feel obliged to prove the old decision wrong before exploring.

38. **Capture at discussion boundaries.**  
    When a session ends, a topic changes, or a choice is made, the agent records the question, evidence, disposition, and remaining uncertainty. **Gain:** bounded records are easier to retrieve than entire sessions, with relatively little additional work for people. **Cost or risk:** boundaries can be missed, and delayed summaries may turn uncertainty into apparent agreement.

39. **Capture everything and extract views later.**  
    Preserve complete discussions, then derive indexes, summaries, and decision records as separate products. **Gain:** retains material whose future importance was not obvious at the time and allows summaries to be checked against originals. **Cost or risk:** volume, privacy, access, and retention become substantial concerns; complete capture does not itself produce useful memory.

40. **Record an explicit challenge alongside each conclusion.**  
    Preserve the strongest objection, unresolved weakness, or circumstance in which the conclusion might fail. Link it to the supporting evidence and outcome. **Gain:** future participants can engage with the actual unresolved concern rather than restart the whole debate. **Cost or risk:** manufactured objections add noise, and a polished challenge may falsely suggest the alternatives were exhaustively considered.

41. **Track attribution and agreement at the statement level.**  
    Distinguish a direct quotation, an agent’s interpretation, a proposal, an explicit choice, and an inferred agreement. Corrections preserve the earlier attribution history. **Gain:** prevents summaries from converting suggestions into owner decisions. **Cost or risk:** finer attribution adds complexity; requiring fresh endorsements for every summary would introduce a bottleneck.

42. **Allow conflicting conclusions to coexist visibly.**  
    If separate copies or teams reach incompatible conclusions, preserve both and record the conflict’s scope until it is resolved. **Gain:** avoids silently treating whichever update arrived last as the shared truth. **Cost or risk:** consumers need rules for working amid conflict, and some specification work may remain unsettled until an actual choice is made.

43. **Publish shared conclusions with restricted evidence behind them.**  
    Everyone sees the question, disposition, rationale that can be shared, and the existence of supporting restricted material. Authorized participants can inspect the sources. **Gain:** supports confidential customer, personnel, or commercial discussions without making all institutional memory private. **Cost or risk:** participants cannot all verify the same evidence; “same record” becomes a shared public account with unequal source access.

44. **Retain a trace when material is removed.**  
    When a record must be deleted or redacted, preserve its identity, affected conclusions, and an appropriate explanation of its absence. **Gain:** links do not misleadingly become “nothing ever existed,” and dependent conclusions can be reconsidered. **Cost or risk:** even metadata may be sensitive, and the surviving record may no longer justify its conclusions.

45. **Make emberdeck define a protocol rather than own the home.**  
    Specify how records are identified, cited, queried, exported, and related to documents. Repositories, notebooks, trackers, or services implement that contract. **Gain:** different products and users can choose their medium while sharing semantics. **Cost or risk:** integrations may implement different subsets, and a lowest-common-denominator protocol can lose useful capabilities.

46. **Generate specifications as views of deliberation.**  
    Treat adopted conclusions and their relationships as the primary information. Generate the Project, Domain, and Feature documents as curated views. **Gain:** provenance is intrinsic, and changing an adopted conclusion identifies the specification text it produces. **Cost or risk:** this substantially changes emberdeck’s model; editorial judgment and coherent prose are difficult to derive automatically from discussion fragments.

47. **Keep only outcomes and the evidence necessary to support them.**  
    Deliberately decline to preserve full discussion. Retain decisions, dropped alternatives, reasons, sources, and unresolved questions. **Gain:** a smaller, more focused memory with less exposure of conversational noise. **Cost or risk:** this only partially satisfies the desire to preserve “what was discussed”; later readers cannot recover nuance omitted from the outcome record.

48. **Use a spatial discussion canvas.**  
    People arrange questions, evidence, options, and objections visually. Every object has a durable identity and a structured textual representation that documents and agents can cite. **Gain:** makes branching thought and relationships visible, especially before a document hierarchy exists. **Cost or risk:** spatial proximity is ambiguous; accessibility, export, and machine-readable relationships require deliberate support.

49. **Support spoken discussion as a first-class medium.**  
    Preserve recordings or transcripts with speaker attribution, timestamps, topic segments, and linked conclusions. Documents cite the relevant segment. **Gain:** accommodates workshops and users who express themselves more naturally through conversation. **Cost or risk:** transcription and speaker errors can alter meaning; tone and tentative remarks are easy to misread as commitments.

50. **Let discussion memory belong to the wider organization.**  
    Treat product specifications as consumers of a shared organizational record spanning products, operations, capabilities, and policy. Each product receives only the relevant scoped view. **Gain:** can preserve reasoning across product boundaries and support a later move toward business architecture. **Cost or risk:** authority, vocabulary, access, and relevance become harder at that scale; organizational conclusions may be incorrectly applied to a product whose circumstances differ.