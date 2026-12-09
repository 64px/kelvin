# Kelvin first run: research, judgment and a new design

Written 2026-12-09 for the owner's verdict that the current onboarding is "completely useless, very mid".
Code read in the frozen worktree `/Users/hridyaagrawal/Honey/kelvin-wt/audit` (commit `98a8c364c`). Pictures read from `~/kelvin-build/tmp-onboard/snap/` and `~/kelvin-build/snap/onboard/`. Web pages were fetched and read with `curl` (the brief forbids sub-agents). No binary was run, nothing in any repository was edited.

## 0. The short version

The current first run is KiCad's own start wizard in a nicer skin, plus an agent page and a start page. It asks four things (colour theme, how to copy KiCad settings and library tables, which agents to wire up, what to open) before the user has seen a single board of their own. It proves none of Kelvin's three promises (speed, modern interface, agents). It also loses things a KiCad veteran cares about: custom hotkeys are not carried over, the KiCad key set is not chosen and is forgotten at every launch, and the settings copy can fail without a word.

The research agrees on a small set of rules. A switcher's first run has one job: put the user's own work and habits in front of them within a minute, then prove the one thing they came for on that work. Everything else waits until the moment it is needed. The best migration flows (Warp from iTerm2, Cursor from VS Code, Dia from Arc and Chrome, Linear and Notion importers, Blender's keymap choice, JetBrains' keymap suggestion) are short, optional, preview what they will bring, say what they could not bring, and leave the source untouched.

The ten changes that matter most are listed in section 4.12.

Sources opened and read: see the count at the end of Part 1.

---

# Part 1. Research

Format per source: title, author, date, URL. Then the lesson for Kelvin and one short quote. Quotes are copied from the fetched page. Where a source is a vendor page, a forum post or a blog, the line says so. "Date: n/d" means the page shows no date.

## 1.A Onboarding research and guidelines

1. **Mobile-App Onboarding: An Analysis of Components and Techniques.** Alita Kendrick, NN/g, 2020-06-21. https://www.nngroup.com/articles/mobile-app-onboarding/
   Lesson: onboarding has an interaction cost even when skipped; tutorials did not improve task performance in NN/g's tests; in-context tips beat a tutorial. Onboarding is justified only for needed setup, tailored apps and genuinely new workflows. Kelvin's veteran has a mental model (KiCad) to build on.
   Quote: "we recommend professionals avoid creating app onboarding whenever possible and instead spend your resources making the UI more usable."

2. **Designing Empty States in Complex Applications: 3 Guidelines.** Kate Kaplan, NN/g, 2021-09-19. https://www.nngroup.com/articles/empty-state-interface-design/
   Lesson: an empty panel is a teaching surface: status, learning cue, direct path to the key task.
   Quote: "Empty states that are intentionally designed — not left as an afterthought — can be used to: Communicate system status to the user"

3. **Progressive Disclosure.** Jakob Nielsen, NN/g, 2006-12-03. https://www.nngroup.com/articles/progressive-disclosure/
   Lesson: defer rare and advanced choices (here: library table mode, path variables, agent configs) to a second layer.
   Quote: "Progressive disclosure defers advanced or rarely used features to a secondary screen, making applications easier to learn and less error-prone."

4. **Response Time Limits.** Jakob Nielsen, NN/g. https://www.nngroup.com/articles/response-times-3-important-limits/
   Lesson: the 0.1 s, 1 s, 10 s limits set the budget for the import and the first board open; a migration longer than 10 s needs real progress.
   Quote: "0.1 second is about the limit for having the user feel that the system is reacting instantaneously, meaning that no special feedback is necessary except to display the result."

5. **Onboarding (Human Interface Guidelines).** Apple. https://developer.apple.com/design/human-interface-guidelines/onboarding (read through Apple's JSON copy of the page)
   Lesson: fast, fun, optional; teach by interaction; contextual tips instead of one flow; postpone nonessential setup; if skipped, never show again but keep it findable; no licence text or rating prompts before engagement.
   Quote: "design a flow that's fast, fun, and optional." and "Postpone nonessential setup flows or customization steps."

6. **Placeholder Pages.** GNOME Human Interface Guidelines. https://developer.gnome.org/hig/patterns/feedback/placeholders.html
   Lesson: an empty first view needs a heading, one line of guidance and a button that does the job.
   Quote: "It can also be a good idea to include controls for relevant actions, such as adding content or starting a setup assistant."

7. **Teaching tips.** Microsoft Learn, Windows app design. https://learn.microsoft.com/en-us/windows/apps/design/controls/dialogs-and-flyouts/teaching-tip
   Lesson: tips are transient, never carry critical information, and should be staggered across sessions.
   Quote: "Try to avoid showing teaching tips too often. Teaching tips are most likely to each receive individual attention when they are staggered throughout long sessions or across multiple sessions."

8. **Walkthroughs (UX guidelines).** Visual Studio Code extension API. https://code.visualstudio.com/api/ux-guidelines/walkthroughs
   Lesson: a checklist of steps, each with an action (a verb), few steps, one walkthrough.
   Quote: "Don't: Add an excessive number of steps in a single walkthrough"

9. **Designing better user onboarding experiences: a conversation with Krystal Higgins.** Adobe blog, 2022-01-06 (author of the book "Better Onboarding", A Book Apart, 2021). https://blog.adobe.com/en/publish/2022/01/06/krystal-higgins-better-user-onboarding
   Lesson: guided interaction is the middle between front-loaded instruction and unsupported immersion; guidance belongs at the moment of action and the follow-up after it; map from core use back to the entry point; measure time to core use and 30 to 90 day retention.
   Quote: "The best onboarding experiences guide people as they interact, instead of explaining things in narrative form." and "They just want to start using the product, so they skip or ignore the tutorial."

10. **Scott Belsky on the importance of your product's first mile.** Intercom blog (podcast and transcript). https://www.intercom.com/blog/podcasts/scott-belsky-behance-benchmark/
    Lesson: in the first 15 to 30 seconds the user is not willing to learn; do things for them; the first mile is the last thing a team builds and must be revisited.
    Quote: "In the first 15-30 seconds of every new customer's experience of a product, they are lazy, vain and selfish."

11. **Making Product Value Obvious.** Luke Wroblewski, blog (Goodreads mirror), 2024-04-29. https://www.goodreads.com/author_blog_posts/24723711-making-product-value-obvious
    Lesson: tours and splash screens are a jump to an answer; show value through the product's own interaction; be clearer than feels needed.
    Quote: "The two become inseparable and the design feels inevitable unlike intro tours that feel bolted-on or like band-aids."

12. **Let the AI do the Onboarding.** Luke Wroblewski, 2025-10-09. https://www.goodreads.com/author_blog_posts/26144381-let-the-ai-do-the-onboarding
    Lesson: for an agent product, show the agent doing the work on the user's data and let them refine it. Direct model for Kelvin's agent moment.
    Quote: "AI does the creation, people do the curation." and "Rather than learning then doing, people observe then refine."

13. **4 Tips for a Great First-Use Experience.** Warren Croce, UXmatters, 2013-05-05. https://uxmatters.com/mt/archives/2013/05/4-tips-for-a-great-first-use-experience.php
    Lesson: first use starts at first contact and runs on; a struggle in the first use costs the return visit.
    Quote: "if using it feels like a struggle the first time users try your product, you'll have a hard time wooing them back."

14. **Samuel Hulick on building better onboarding.** Intercom blog interview (UserOnboard). https://www.intercom.com/blog/podcast-samuel-hulick-onboarding/
    Lesson: onboarding is about the better version of themselves the user hopes to become, not about walking features. Hulick's UserOnboard teardown index (https://www.useronboard.com/onboarding-teardowns/, read, a link list only) is the source of the teardown tradition.
    Quote: "I really look at it less from a standpoint of dragging people by the ear to activating features or click “next” 20 times in a tooltip tour."

15. **Slack: an In-depth User Onboarding Teardown.** UserGuiding (a teardown in Hulick's style), n/d. https://userguiding.com/blog/slack-user-onboarding-teardown
    Lesson: empty states carry channel suggestions and keyboard shortcuts at the moment the user looks at an empty space; the founder and the invitee get different flows.
    Quote: "Slack puts channel suggestions and keyboard shortcuts on empty slates"

16. **Duolingo's delightful user onboarding experience.** Appcues "Good UX", n/d. https://goodux.appcues.com/blog/duolingo-user-onboarding
    Lesson: gradual engagement: value first, account later; ask the one question that changes what you show (level), not many.
    Quote: "an onboarding tactic that involves postponing registration for as long as possible"

17. **Examining Organic Tutorials.** Game Developer (Gamasutra), n/d. https://www.gamedeveloper.com/design/examining-organic-tutorials
    Lesson: game onboarding teaches by ordering the first levels so the player learns by doing. Kelvin's equivalent: the first task on the user's own board teaches the tool.
    Quote: "builds the learning or tutorial of the game directly into the level design itself as opposed to separate learning conditions."

## 1.B Data on tours, activation and time to value

18. **What 550M data points say about your product tour.** Chameleon, n/d (2025 data). https://www.chameleon.io/blog/mastering-product-tours
    Lesson: a vendor report, so treat with care. User-clicked tours finish far more than delay-triggered ones; three or four steps finish, seven or more do not; modals are dismissed about half the time.
    Quote: "Click-triggered product tours have a 67% completion rate, the highest of any trigger type. Compare that to a sad 31% for tours triggered after a set delay." and "7+ steps? Only 16% make it to the end"

19. **What We Learned Analyzing 15 Million Product Tour Interactions.** Chameleon, n/d (older data). https://www.chameleon.io/blog/product-tour-benchmarks-highlights
    Lesson: progress indicators help; self-serve tours beat forced ones.
    Quote: "Progress indicators improve tour completion rate by 12% and decrease the rate at which a tour is dismissed by 20%"

20. **Yes, product tours still work.** Chameleon, n/d. https://www.chameleon.io/blog/product-tours-still-work
    Lesson: pick three to five things; the rest goes to contextual tooltips and docs; let the user start the tour.
    Quote: "Pick your top 3-5 features. Everything else goes in contextual tooltips or help docs."

21. **User Onboarding Statistics 2026: Data From 974 Tours.** UserGuiding, 2026 (vendor data, Aug to Oct 2026). https://www.userguiding.com/blog/user-onboarding-stats/
    Lesson: the median tour is finished by under a fifth of users; auto-started tours do worst.
    Quote: "Tours that start automatically were finished less often: a median completion rate of 16.7%, against 49.3% for tours launched manually or by a custom trigger."

22. **What is a good activation rate.** Lenny Rachitsky and Yuriy Timen, 2022-10-25 (survey of 500+ products). https://www.lennysnewsletter.com/p/what-is-a-good-activation-rate
    Lesson: define the activation milestone as the earliest point that shows value and predicts retention; the usual error is setting it too early (sign-up) or too late.
    Quote: "Your activation milestone (often referred to as your “aha moment”) is the earliest point in your onboarding flow that, by showing your product’s value, is predictive of long-term retention."

23. **Define Your Aha Moment.** Reforge guide, as summarised by eChai. https://echai.ventures/startingup/r/define-your-aha-moment--bc-r209 (a summary page only; the full guide is behind Reforge)
    Lesson: setup, aha and habit are separate moments; most onboarding designs only for setup.
    Quote: "Setup, aha, and habit are separate moments, most onboarding only designs for setup and stops too early"

24. **The aha moment guide.** Appcues, n/d (vendor). https://www.appcues.com/blog/aha-moment-guide
    Lesson: the faster the aha, the sooner value is proved; Loom links a new user straight to their team's existing videos so the first screen is not empty.
    Quote: "The faster you get users to their aha moment, the sooner you prove your product's value prop to them."

25. **How to Build and Scale Onboarding (Superhuman).** Gaurav Vohra, First Round Review, n/d. https://review.firstround.com/superhuman-onboarding-playbook/
    Lesson: the closest precedent for Kelvin's user: experts with years of habits switching tools, onboarded to a keyboard-driven product. Human 1:1 onboarding (90 minutes, later 30) taught shortcuts "like a piano lesson". The first self-serve version taught navigation ("eat their vegetables"); the version that taught only the controls needed to reach Inbox Zero raised activation from 40% to 50%. Rule: teach the few actions that reach the aha, not the whole map.
    Quote: "This shift had astounding results: “e” and “h” usage increased by 50%, and self-serve activation rates improved by 25%, from 40% to 50%." and "If you are going to disturb the user, it needs to be for something extremely valuable."

## 1.C Migration and import flows (the heart of this report)

26. **Migrate to Warp from iTerm2.** Warp docs. https://docs.warp.dev/getting-started/migrate-to-warp/migrate-to-warp-from-iterm2/
    Lesson: the best direct analogue. Reads the incumbent's preference file, imports theme, font, keybindings, hotkey window, shows a preview where the user keeps or skips each part, then offers the agent for what the importer missed, with "show me a diff before applying".
    Quote: "Warp imports your iTerm2 profile automatically, bringing over theme, font, keybindings, hotkey window, and more in a few clicks." and "Choose which settings to keep or skip on the preview screen."

27. **VS Code migration.** Cursor docs. https://cursor.com/docs/configuration/migrations/vscode
    Lesson: one button brings extensions, themes, settings and keybindings from VS Code. (The copy fetched carried a different company name in its page title; the content is Cursor's migration page.) A forum thread, https://forum.cursor.com/t/how-to-undo-import-vs-code-extensions-and-settings/175066 , is titled as a request for an undo of the import, which tells you what users fear. Its body did not load in my fetch, so only the title is evidence.
    Quote: "One-click import ... Under "VS Code Import", click the Import button"

28. **IDE settings backup and sync.** JetBrains IntelliJ IDEA docs. https://www.jetbrains.com/help/idea/sharing-your-ide-settings.html
    Lesson: import from VS Code or a previous version, and the user picks components in a dialog.
    Quote: "Select the settings you want to apply in the Select Components to Import dialog that opens and click OK."

29. **Configure keyboard shortcuts.** JetBrains docs. https://www.jetbrains.com/help/idea/configuring-keyboard-and-mouse-shortcuts.html
    Lesson: the IDE suggests a keymap from the environment and lets you pick the one from the editor you came from; predefined keymaps are never edited, a modified copy is made. A "keymap from where I came" is a standard feature.
    Quote: "select the one that matches shortcuts from another IDE or editor you are used to (for example, Eclipse or NetBeans)."

30. **Defaults (first launch).** Blender Manual 2.80. https://docs.blender.org/manual/en/2.80/getting_started/configuration/defaults.html . Also the current manual, https://docs.blender.org/manual/en/latest/getting_started/configuration/index.html (sections Splash Screen, Keymap, Industry Compatible Keymap).
    Lesson: Blender 2.8 put the keymap and select-button choice on the first-launch splash, with a "Blender 2.7x" preset for returning users and an "Industry Compatible" preset for people who use many tools. The splash is the setup. (The two developer issues on the design, projects.blender.org #54963 and #56510, are behind a bot wall and were not read.)
    Quote: "When you start Blender for the first time, the interactive region of the Splash Screen is replaced with a couple of initial preferences to configure how you interact inside Blender." and, of the "Blender 2.7x" preset, "designed for people upgrading who do not want to learn the updated keymap."

31. **Key Bindings and Shortcuts.** Zed docs. https://zed.dev/docs/key-bindings
    Lesson: one setting, base_keymap, selects VS Code, JetBrains, Sublime and others.
    Quote: "If you’re used to a specific editor’s defaults, you can change your base_keymap through the settings window"

32. **Installing Dia (download page and FAQ).** The Browser Company. https://www.diabrowser.com/download/thanks
    Lesson: three steps; import is step 2 and "optional"; promises "faster in minutes"; a series of helpful emails in the first week.
    Quote: "Import information from your old browser. It's optional, but adding your bookmarks, passwords, history, and extensions will make you feel right at home."

33. **The strategy behind Dia's design.** Charlie Deets, The Browser Company, 2025-06-17. https://browsercompany.substack.com/p/the-strategy-behind-dias-design
    Lesson: the design brief for a switcher: keep core actions familiar, spend a small "novelty budget" where it pays. The first objective is to let anyone switch on an ordinary morning.
    Quote: "The first objective of Dia’s design is to allow anyone to switch to Dia at 10am on a Tuesday morning."

34. **Dia's AI browser starts adding Arc's 'greatest hits' to its feature set.** Sarah Perez, TechCrunch, 2025-11-03. https://techcrunch.com/2025/11/03/dias-ai-browser-starts-adding-arcs-greatest-hits-to-its-feature-set
    Lesson: after the first-run import, the company ported the habits of its power users (custom keyboard shortcuts, picture-in-picture) because veterans asked.
    Quote: "Already, Dia has added other features from Arc’s “greatest hits,” like turning Google Meet into a picture-in-picture player automatically when you switch tabs and custom keyboard shortcuts."

35. **Initial thoughts on the Arc browser.** Chuck Grimmett, personal blog, 2023-12-05. https://cagrimmett.com/2023/12/05/initial-thoughts-on-the-arc-browser/
    Lesson: a real early user: shortcut collisions with the web apps are the first friction; the answer was a per-shortcut priority switch.
    Quote: "There are some conflicts with shortcuts Gutenberg uses and what Arc uses, such as command + S for the sidebar."

36. **How Arc Browser Introduces AI Feature Using Progressive Disclosure.** onboardme (Substack), n/d. https://onboardme.substack.com/p/how-arc-browser-introduces-ai-max-feature
    Lesson: Arc teaches one new feature (Max) by a hands-on guided demo of about 90 seconds, two features only. A blog teardown, not Arc's own account.
    Quote: "takes just 90 seconds to complete"

37. **Design Critique: Arc Browser (iOS App).** IXD@Pratt, 2026-09. https://ixd.prattsi.org/2026/09/design-critique-arc-browser-ios-app/
    Lesson: polish gives an immediate positive reaction; discoverability of an invisible gesture needs a dismissible nudge for the first few times. Note: this critique reviews the Arc phone app, not the desktop first run. I could not reach Arc's own help centre (bot wall) or a true teardown of the desktop first-run film.
    Quote: "A good fix would be a brief, dismissible prompt (“pinch to summarize this page”) the first few times a summary-worthy page loads"

38. **Raycast v0.59 changelog.** Raycast, 2026-05-13. https://www.raycast.com/changelog/macos/0-59
    Lesson: a new first-run flow for new users and a separate migration flow for people coming from the previous version; a product treats its own major upgrades as a migration.
    Quote: "Experience a brand new onboarding flow as a first time Raycast user, or choose to migrate from the previous version of Raycast as an existing user with the migration flow."

39. **Import Guide.** Linear docs. https://linear.app/docs/import-issues
    Lesson: a dedicated importer beats CSV; decide what is worth bringing ("clean break"); pilot with a few teams; import can be deleted in bulk.
    Quote: "we recommend using a dedicated importer whenever possible as they retain much more data from the original source, are easier to use, and provide the option to delete an import in bulk"

40. **Import data into Notion.** Notion Help. https://www.notion.com/help/import-data-into-notion
    Lesson: state up front what imports and what does not; never lose anything silently.
    Quote: "Notion brings in what it can and lists the files it skipped, so nothing disappears quietly."

41. **Free your notes (Importer plugin).** Steph Ango (kepano), Obsidian blog, 2023-07-12; README of obsidian-importer. https://obsidian.md/blog/free-your-notes/ , https://raw.githubusercontent.com/obsidianmd/obsidian-importer/master/README.md
    Lesson: the importer lists every source app by name; the promise is no lock-in, plain files.
    Quote: "Apps come and go, but the files you create should last."

42. **Easily Migrate from KiCad EDA to Altium.** Altium (vendor marketing), n/d. https://www.altium.com/altium-designer/migrate/kicad-eda
    Lesson: the incumbent EDA vendor courts KiCad users with an Import Wizard that converts projects and libraries and a migration log. Kelvin has the reverse advantage: no conversion at all. Vendor claims, not evidence.
    Quote: "The Import Wizard tool in Altium Designer converts your KiCad projects to Altium’s file format in minutes."

43. **Feature overview.** Horizon EDA docs. https://docs.horizon-eda.org/en/stable/feature-overview.html
    Lesson: an EDA alternative lists KiCad footprint import as a feature, not a wizard step.
    Quote: "Importing KiCad footprints is supported as well."

## 1.D KiCad users, their pains, and expert transfer

44. **Getting Started in KiCad 10.0.** KiCad documentation. https://docs.kicad.org/10.0/en/getting_started_in_kicad/getting_started_in_kicad.html
    Lesson: KiCad's own first run, which Kelvin ported: a Welcome window, a question about fresh versus imported settings, then libraries. Every KiCad veteran has seen this and has an expectation of it.
    Quote: "The first time you open KiCad, a Welcome window appears to guide you through the initial setup."

45. **What is preventing you from upgrading to KiCad V10?** KiCad forum thread, 127 posts, from 2026-03-20 (read through the forum's JSON). https://forum.kicad.info/t/67751
    Lesson: upgrades hurt at the library tables and the path variables, which a switcher to Kelvin will meet at the same place.
    Quote: "I tried upgrading from 9.0.7 to 10.0.0 but it broke my libraries. I first noticed that the 3D objects were no longer showing in PCB then I noticed all my libraries had exclamation points and couldn’t be found." (cheezemanrich, post 8) and "the v10 libraries are all renamed from .kicad_sym to .kicad_symdir" (scone, post 13)

46. **KiCad 7.0 released (Hacker News).** HN item 34769574, 2023-02-13. https://news.ycombinator.com/item?id=34769574 (read through the Algolia API)
    Lesson: three recurring user voices: migration is painful, part libraries confuse people from Eagle, and teams stay on the incumbent because of process inertia.
    Quote: "I wish they made migration easier." (varispeed) and "Don't underestimate the inertia of processes at established companies." (fest)

47. **Improve Your KiCad Productivity With These Considered Shortcut Keys.** Hackaday, 2025-07-17 (comments). https://hackaday.com/2025/07/17/improve-your-kicad-productivity-with-these-considered-shortcut-keys
    Lesson: veterans customise KiCad's keys, keep them in `user.hotkeys`, lose them at major upgrades, and carry the file by hand.
    Quote: "It does seem to forget (annoying) but the good thing is they’re all stored in a user.hotkeys file, in the config directory"

48. **Review: LibrePCB Hits Version 1.0.** Hackaday, 2023-10-03. https://hackaday.com/2023/10/03/review-librepcb-hits-version-1-0/
    Lesson: an alternative EDA won a reviewer by matching the habits of the tool they left.
    Quote: "the user interface was particularly intuitive for me as a former Eagle user"

49. **Dips and Ceilings: Understanding and Supporting Transitions to Expertise in User Interfaces.** Joey Scarr, Andy Cockburn, Carl Gutwin, Philip Quinn, CHI 2011 (full paper read from the author's copy). https://csse.canterbury.ac.nz/andrew.cockburn/papers/blur.pdf
    Lesson: the research base for expert switchers: few users ever move to expert techniques on their own; the switch needs prompting, a small performance dip and a high ceiling; "calm notification" that shows the expert equivalent of what the user just did, with a one-to-one mapping, works. The paper reports that earlier work got 72.8% hotkey use from forced use and 66.6% from audio feedback.
    Quote: "Interface guidelines encourage designers to include shortcut mechanisms that enable high levels of expert performance, but prior research has demonstrated that few users switch to using them."

Also found, not counted as read (abstract or title only through search summaries, full text not opened): Cockburn, Gutwin, Scarr, Malacria, "Supporting novice to expert transitions in user interfaces", ACM Computing Surveys 2014; Malacria et al., "Promoting hotkey use through rehearsal with ExposeHK", CHI 2013; Lane, Napier, Peres, Sandor, "Hidden costs of graphical user interfaces: failure to make the transition from menus and icon toolbars to keyboard shortcuts", IJHCI 2005; Flux's KiCad and Altium import docs (docs.flux.ai pages loaded as empty shells; the summary is the search tool's); DaVinci Resolve's keyboard presets (search summary plus a Blackmagic forum thread that did not load: users report the Premiere preset "doesn't read & translate personal keyset mapping files", so presets for another tool's defaults are only approximate).

## 1.E Count, gaps, honesty

**Sources opened and read: 49** (items 1 to 49; item 14 counts its teardown index as part of it; item 27's forum thread and item 30's two Blender issues are not counted as read).

Not read, or not reachable, although the brief named them: Arc's own help centre and first-run film (bot wall; Arc is covered by items 35 to 37 and 32 to 34, which are secondary), Medium essays (Belsky's "Crafting the First Mile", blocked; the Intercom interview above covers it), Notion's own onboarding flow, Figma, Craft, Cron/Notion Calendar, Things, Loom (only through item 24), Framer, Descript, Tana, Fusion 360, Onshape, Affinity, EasyEDA, tscircuit, Julie Zhuo, Growth.design, Reforge's full guide, Intercom and Appcues tour benchmarks (Chameleon and UserGuiding data used instead), Reddit. For these the report makes no claim.

---

# Part 2. Principles for the first run of a professional tool that people switch to

Each rule: source numbers refer to Part 1; a test an implementer or a researcher can run.

**P1. Time to own work.** The user's own board is on screen, at speed, within one minute of first launch, with at most one decision on the way.
Sources: 33 ("10am on a Tuesday"), 10, 25, 22.
Test: stopwatch from first launch to "own board rendered" on a machine with a KiCad profile. Target 45 s median, 90 s worst. Count the decisions; target one.

**P2. Bring everything the user already built, by detection, not by asking.** Find the incumbent's settings, keys, themes, libraries and recent files; show what was found with counts; default to "bring it".
Sources: 26, 27, 28, 32, 38, 39.
Test: on a fixture KiCad profile (settings, 30 custom hotkeys, 2 colour themes, 12 library entries, 15 recent projects), after first run list what arrived. Everything on the importable list arrived or is reported as not imported.

**P3. Preview, choose per part, report.** One screen shows each part (settings, keys, themes, libraries, recents) with a count and a switch, and after the import a report says what came, what did not and why.
Sources: 26 ("keep or skip"), 28, 40 ("nothing disappears quietly"), 42 (migration log), 39.
Test: break one part on purpose (unreadable library table). The report names it and the rest still imports.

**P4. The incumbent's keys are the default for an incoming expert, and custom keys travel.** Pre-select the keymap of the tool they came from, migrate their custom bindings, keep the choice across launches, and show a calm bridge for anything new.
Sources: 29, 30, 31, 47, 49, 35, 34.
Test: import a profile with a custom `user.hotkeys`; quit; relaunch; every custom key still works and the status shows which keymap is active.

**P5. Never touch the source; stay reversible; no lock-in.** The incumbent's folder is read only; the same files open in both tools; every import step can be undone or redone.
Sources: 41, 39 ("delete an import in bulk"), 27 (the undo thread's title), 48.
Test: checksum the KiCad settings folder before and after first run (must be equal); open and save a project in Kelvin, then open it in KiCad.

**P6. Few steps, one decision per step, every step skippable, defaults that work.** Four steps at most; skipping all gives a working tool.
Sources: 18 (3 and 4 steps finish, 7+ do not), 8, 5 ("fast, fun, and optional"), 3, 1.
Test: press Enter or Esc at every screen; the tool is usable. Count screens before the first board; target one.

**P7. Defer what is not needed now.** Appearance, update checks, agent wiring, library table mode and support prompts wait until their moment.
Sources: 5 ("Postpone nonessential setup"), 3, 9, 10.
Test: list every question in the first run and mark which one blocks opening a board. Only the migration confirmation may remain.

**P8. Teach by doing, on the user's own work.** The first lesson is an action on the user's board, not a description.
Sources: 5, 9, 11, 25, 17, 12.
Test: the first-run "completed" event is an action on the user's file (opened, checked, one edit), not a click on Next.

**P9. One aha, named, measured.** Define the value moment and make the first run lead to it. Setup, aha and habit are separate.
Sources: 22, 23, 24.
Test: write the aha in one sentence and the event that proves it; the first run is judged by the share of users who reach it in session one.

**P10. Prove the differentiator on the user's file.** The user came for speed and agents. Show speed on their board and an agent doing one real thing there.
Sources: 11, 12, 10 ("do it for them"), 25.
Test: the board-open time and the first check time are visible without opening any menu.

**P11. A tour, if any, is chosen by the user and cannot ambush.** Auto-started tours are finished by about a third as many people as user-started ones; modals get dismissed about half the time.
Sources: 18, 21, 20, 19, 7.
Test: no first-run element opens without a user action, except the single migration screen the user launched Kelvin to reach.

**P12. Teach in context, once, calmly, and cap it.** A short hint at the moment of need, tied to the action, shown a few times, never critical, easy to turn off.
Sources: 49 (calm notification), 5, 7, 37, 9.
Test: the hint count per session is capped and logged; turning hints off with one switch silences all of them.

**P13. Empty states teach and offer the action.** Each empty surface says what belongs there and has the button that fills it.
Sources: 2, 6, 15, 24 (Loom).
Test: walk every panel with no project open and no board data; each has a sentence and a button.

**P14. A searchable safety net in the incumbent's words.** The command palette finds a command by its KiCad name, menu path or old key, and shows the new key.
Sources: 26 (the importer is itself a palette command), 49 (one-to-one mapping), 47, 31.
Test: type ten KiCad menu names and old shortcuts; each finds the right Kelvin command first.

**P15. Respect the familiarity budget.** Keep the expert's vocabulary and add new words beside it, spend novelty only where it pays.
Sources: 33, 48, 29.
Test: a KiCad veteran finds Board Setup, Update PCB from Schematic, DRC, Plot in under 10 seconds each without help.

**P16. Say what you will write, show it, ask once.** Anything that writes outside the app (agent configs, library tables) names the file, shows the change and writes only on consent.
Sources: 26 ("show me a diff before applying"), 5 (permission requests at the moment of need).
Test: every write has a visible list of files and a way to undo it.

**P17. Do not ask before value.** No sign-in, no licence text, no donation or rating prompt before the user got value.
Sources: 5, 16, 10.
Test: the first support prompt appears only after the activation event.

**P18. Show how long and how far.** Show steps and time; real progress for anything over a second.
Sources: 4, 19 (progress indicators), 6.
Test: each wait over 1 s has a progress readout; any wait over 10 s has a cancel.

**P19. Onboarding is a journey with a front door that stays open.** Replayable, findable in Help and the palette, and it comes back when the situation changes (new major version, new machine, settings reset).
Sources: 5, 9, 38, 1 (onboarding applies at redesigns), 32 (first-week emails).
Test: a person who skipped on day 1 finds the setup again in under 15 seconds without documentation.

**P20. Measure the first run, locally.** Time to own board, imports accepted, skips, first check, first agent action, day-7 use. Kelvin sends no usage data, so the numbers stay on the machine and leave only by the user's choice.
Sources: 9, 22, 23, 12.
Test: a local ledger exists, is readable, and a user can send it with one click.

**P21. Account for the dip.** Switching costs speed at first. Reduce the dip by keeping their keys and by giving a one-to-one bridge, and show the gain early to pay for it.
Sources: 49, 25.
Test: time to do five common tasks on day 1 versus a KiCad baseline; target within 1.3 times on day 1, faster by day 7.

## What to cut

The research says people skip, dismiss or resent these. Each is a pattern in this list; Part 3 marks where Kelvin has one.

- A multi-page wizard before the first real screen (P6, 1, 18).
- Questions the program can answer or default: appearance, library table method, update checks (P7, 5).
- Auto-started or timed tours and carousels; "Next" clicked twenty times (P11, 14, 18, 21).
- Explaining a technical mechanism (what a library table is, what "chained" tables are) in a setup page (3).
- A "what happens next" preview list instead of doing the thing (9, 11, 10).
- Video or text lessons for multi-step workflows (18's own quote: videos for multi-step workflows are "cognitively heavy").
- Asking for stars, sponsorship or ratings before the user has had a win (5, 10).
- Modal dialogs for non-critical teaching (18: nearly half are dismissed).
- Teaching the whole map instead of the three or four moves that reach value (25).
- Hidden or silent failure of an import (40, 42).
- Showing the intro again or making it unskippable (5).
- Account creation or sign-in before value (16, 5).

---

# Part 3. Kelvin today

## 3.1 The current first run, step by step

Where it lives: `crates/app/src/start_wizard/` (`mod.rs`, `view.rs`, `view_kicad.rs`, `view_agents.rs`, `view_start.rs`, `agents.rs`), `crates/app/src/intro.rs`, `crates/app/src/support.rs`, `crates/app/src/update_notice.rs`, `crates/app/src/project_manager/welcome.rs`, `crates/ax/src/ax/install.rs`, `clients.rs`, `crates/engine/src/project/start_wizard.rs`. Pictures: `~/kelvin-build/tmp-onboard/snap/*.png` (current full-window version; the folder `~/kelvin-build/snap/onboard/` holds an older dialog version with a "What happens next" list and a Libraries page that the code no longer has).

**Trigger.** `State::check_start_wizard` (`start_wizard/mod.rs`, called from `shell/mod.rs:714`) builds the wizard only when Kelvin's settings folder is invalid or a library table is missing (`StartWizard::new` returns `None` otherwise). So it shows once per machine and never again. There is no command that reopens it (`open_start_wizard` has no caller outside the scene code and its own check).

**0. Intro film.** If the settings are new, `start_intro` plays `kelvin-intro.mp4` (muted) over the app: any key skips ("Press any key to skip"), it gives up if the film does not start in 1.6 s, and it is off under reduced motion (`intro.rs`: `START_LIMIT`, `view`). The film file exists in the repo at `assets/brand/film/kelvin-intro.mp4`; `docs/design-bar.md` section 7 describes it as 7.8 s long at design time. It is shown over the wizard before the user can read anything.

**1. Welcome** (`start-wizard-1440x900.png`). Masthead with the Kelvin wordmark and a four-step indicator (Welcome, Your KiCad, Agents, Start). Title "Welcome to Kelvin", lead "An agent-native PCB tool that opens your KiCad projects as they are." Then one question: Appearance, as three large cards (Light, Dark, Follow the system), each with a real board rendered in that look. The note "You can change this later in Preferences." Footer: "Cancel setup" and "Next".

**2. Your KiCad** (`start-wizard-kicad-1440x900.png`). Title "Bring your KiCad with you", lead "Your settings and libraries come along. Your KiCad folder is only read." Left column "Settings": one row per KiCad version found (KiCad 10.0, KiCad 9.0) with the path in monospace and a summary such as "Preferences, 3 symbol libraries, 2 footprint libraries, 4 recent projects", plus "Start fresh" and "Choose another folder…". Right column "Symbol and footprint libraries": My KiCad library tables, The standard KiCad libraries, No libraries yet, and a ticked "Update built-in libraries to KiCad 10 (recommended)". Below: "KiCad is installed at /Applications/KiCad/KiCad.app. Both programs can open the same projects." and three facts: "The same files", "KiCad keys too" (Alt K), "KiCad stays". Footer: Cancel setup, Back, Skip, Next. If no KiCad is found (`start-wizard-kicad-none-1440x900.png`) the lead says "No KiCad settings were found here, so Kelvin starts with its defaults." and the page still shows the library choice.

**3. Connect your agents** (`start-wizard-agents-connected-1440x900.png`). Lists agents found on the computer (Claude Code, Cursor, Zed in the picture; the code also knows Codex, Droid, Claude Desktop, VS Code, Windsurf, Gemini CLI). Each row has a tick, the files it will change ("In ~/.claude.json and a skill in ~/.claude/skills/kelvin"), and a status (Connected, or "A different kelvin entry is already there: …" with a Replace button). A right column has "Inside Kelvin" (Ctrl J) and "Any other agent" with the command `kelvin mcp --attach` and a Copy button. The primary button reads "Connect 1 agent and continue" and writes the config files on click. Skip is available. The lower half of the page is empty.

**4. Where do you want to start?** (`start-wizard-start-1440x900.png`). Three columns: "Your recent KiCad projects" (text rows with name and folder, read from KiCad's `file_history`), "Demo boards" (two boards with real renders and facts such as "1125 footprints, 10 layers"), "Something new" (a big New project card). A note: "Kelvin sends no usage data. It checks GitHub once a day for a new version; turn that off in Preferences." Footer: Cancel setup, Back, Finish. Clicking a project calls `start_wizard_open_project`, which finishes the setup (writes settings, copies from KiCad, creates library tables) and then opens the project. At 960 by 640 the page scrolls and the lower demo and the New card are cut off (`start-wizard-start-960x640.png`).

**5. Cancel.** "Cancel setup" opens "Cancel the setup? If you cancel the setup, Kelvin chooses default settings for you." with Keep going and "Use default settings". Cancel does not cancel; it applies defaults (`start_wizard_cancel`, ported KiCad behaviour).

**6. After the setup.** The project manager welcome (`support-prompt-1440x900.png`): wordmark, New project, Open, Clone repository, recent projects as cards with real board pictures, size and layer count and "21 days ago", and a footer of tools (Demo projects, Unarchive, Jobsets, Calculator, Image converter, Plugins). A "Listening for agents" line when an agent attaches. On the fifth start (`support::count_start`, `FIRST_AT = 5`) a card "Enjoying Kelvin? One person builds it. Your support keeps it going." with Star on GitHub, Sponsor, Remind me later, Never show again. Update checks start after the setup closes.

**7. Nothing after that.** I searched `crates/app/src` for a tour, coach marks, a first-use hint beside the pointer, or a "what's new" surface and found none. `docs/polish/principles.md` section 4 asks for a pointer hint for the first three uses of a tool; I found no code for it (confidence: likely, from greps for the obvious names). The command palette exists ("Search or run a command", Ctrl K) and the agent bar exists (Ctrl J), but nothing introduces either.

## 3.2 What the code does that the screens do not say

- **Hotkeys do not travel.** The copy of the KiCad folder is `SettingsManager::migrate_from_previous_version`, a port of KiCad's traverser, which skips `*.hotkeys` ("we don't have a reasonable migration handler for them", KiCad source `common/settings/settings_manager.cpp`, `MIGRATION_TRAVERSER::OnFile`) and copies only the `colors` and `3d` sub-folders, so `toolbars/` is also left behind. A veteran's `user.hotkeys` does not arrive. Kelvin reads `user.hotkeys` from its own folder when the KiCad keys are active (`shell/keymap.rs`, `kicad_hotkeys`), so the file would work if it were copied.
- **The keymap choice is not saved.** `State` starts with `Keymap::new(Preset::Kelvin)` (`shell/mod.rs:775`); `Action::SwitchKeymap` (Alt K) swaps the preset in memory (`shell/mod.rs:2612`). I found no code that stores or restores the preset, and the wizard never offers it. A veteran who switches to KiCad keys must do it again at every launch (confidence: likely).
- **A failed copy is silent.** `finish_settings` ends with `let _ = SettingsManager::new(...).migrate_from_previous_version(source);` (`engine/src/project/start_wizard.rs`). The result, which carries per-file copy errors, is discarded. The only error surfaced after the wizard is the library table toast "Library tables not written".
- **Libraries are asked as a question.** Choosing "My KiCad library tables" versus "standard" is KiCad's own question, kept as is. The forum shows why it hurts: KiCad 10 renamed library file extensions and path variables are per major version (item 45), so "import tables" is the choice that breaks on this exact upgrade, and the wizard gives no hint which choice is safe.
- **Open-from-wizard does the writes.** `start_wizard_open_project` finishes the whole setup and opens the project on the same click; if the open fails the user is already past the wizard.

## 3.3 Verdicts against the principles

Pass, Partial or Fail, with evidence.

| Principle | Verdict | Evidence |
| --- | --- | --- |
| P1 Time to own work | **Partial** | Shortest path: Next, Next, Next, then a click on a recent row (v02-onboard.md: "press Next three times, then pick what to open"). Four screens, no time target, never measured. The recent row is text only (`view_start.rs` `recent`), so the user's own board is the least visual thing on the page, while demo boards get renders. The intro film adds seconds before any of it. |
| P2 Bring everything, by detection | **Partial** | KiCad folders are detected (`previous_version_paths`) and summarised with counts (`source_contents`) and the recent list comes from `file_history`. But hotkeys, toolbars and the keymap choice are not brought (3.2), and the choice is all-or-nothing (a radio, not per part). |
| P3 Preview, choose per part, report | **Fail** | No per-part switches, no preview of the result, no report after the copy, and the copy result is dropped (`let _ =`). Counts on the page are of libraries only, not of what will change. |
| P4 Incumbent's keys by default, custom keys travel, choice persists | **Fail** | `Preset::Kelvin` at start, no persistence, `user.hotkeys` skipped by the migration; the page only says "KiCad keys too" (`view_kicad.rs` `same`) as a text tile. |
| P5 Read only, reversible, no lock-in | **Partial** | "Your KiCad folder is only read" is shown and true for the copy; same files in both programs is explained. Weak on reversibility: no "undo the import" and no way to re-run it (no caller reopens the wizard). |
| P6 Few steps, one decision each, skippable | **Partial** | Four steps with Skip on two, so skipping works. But it is four screens where the veteran needs one decision, and the indicator itself advertises the length. Chameleon's data (item 18): 3 to 4 steps finish, long ones do not. |
| P7 Defer what is not needed | **Fail** | Appearance is asked first, library-table mode is asked, agents are wired up, update behaviour is announced, all before a board is open. Only the first of these needs to exist at all. |
| P8 Teach by doing, on own work | **Fail** | The wizard teaches nothing. It ends at a chooser; the first lesson would be whatever the user does next, with no guidance. |
| P9 One aha, named, measured | **Fail** | No aha is defined in the repo's onboarding notes; no event is recorded. |
| P10 Prove the differentiator on the user's file | **Fail** | The speed claim ("7x faster than KiCad 10 on KiCad's own boards", README) appears nowhere in the app. Agents: the user connects a config file and sees no agent do anything. The demo boards show footprint counts, not times. |
| P11 No ambush | **Partial** | No tour exists, which is good. But the first thing a new user meets is a film played automatically over the wizard, and the support card appears at the fifth start whatever the user did. |
| P12 Teach in context, once, capped | **Fail** | No hints, no coach marks, no tips (3.1 step 7). |
| P13 Empty states teach | **Partial** | The start page has "No recent project was found in your KiCad settings." with an Open button, and "This install of Kelvin has no demo projects." The empty board and panels after setup were not examined for this report (outside the files named). |
| P14 Safety net in the incumbent's words | **Partial** | A command palette exists and is shown in the corner of the welcome ("Search or run a command, Ctrl K"). `palette.rs` ranks 30 common queries (`palette_rank_tests.rs`). Whether it finds KiCad menu names and old keys was not verified; no alias table was found. |
| P15 Familiarity budget | **Pass** | The product keeps KiCad's names (design bar: "Use KiCad's terms"; the setup says "Same files", "KiCad keys"). Not a wizard issue. |
| P16 Say what you write, ask once | **Pass** | The agent page names each file, writes only on Connect, and the lead says "Nothing is written until you connect." It does not show a diff, which Warp does (item 26). |
| P17 Do not ask before value | **Partial** | No account, no licence page. The support card is timed by launch count (5), not by a win. Update checking is announced rather than asked. |
| P18 Show how long | **Partial** | A step indicator exists ("Step 2 of 4"-style, in the masthead). No time estimate; no progress readout for the copy (a copy of many files is invisible). |
| P19 Journey with an open door | **Fail** | One run per machine, no reopen command, no "coming from KiCad" page, no first-week anything. Setup comes back only if the settings folder is invalid. |
| P20 Measure locally | **Fail** | No ledger. The privacy line is right (no telemetry), but then the project has no way to learn whether this works. |
| P21 Account for the dip | **Fail** | Nothing handles the first day's friction (keys, vocabulary). The KiCad key set exists and is the strongest asset here; it is not offered or remembered. |

Count of 21 principles: 2 Pass (P15, P16), 9 Partial (P1, P2, P5, P6, P11, P13, P14, P17, P18), 10 Fail (P3, P4, P7, P8, P9, P10, P12, P19, P20, P21).

## 3.4 Looking at the pictures (a designer's read)

- Welcome page: beautiful, and about the wrong subject. About 70 percent of the first screen is a choice between light and dark. The lead sentence ("An agent-native PCB tool that opens your KiCad projects as they are") has no number and no proof. The brand's strongest fact (7 times faster, 0.38 s to load the Jetson board) is on GitHub and not here.
- Your KiCad: dense, two columns of radio rows, jargon ("Update built-in libraries to KiCad 10 (recommended)"), the three "facts" at the bottom are small grey text that the eye skips. The decision that matters (do my keys come with me?) is not on the page.
- Agents: half the page is empty. It is competent engineering (file names, replace logic, per-client marks) shown before the user has any reason to want it. It teaches the plumbing, not the payoff.
- Start: the inversion is the clearest flaw. The user's own boards are plain text lines; Kelvin's demo boards get pictures and facts. The welcome screen after setup already draws the user's boards with real pictures (`welcome.rs`, `plate::draw`), so the capability exists and was not used on this page.
- After setup: the welcome is clean and good. The support card in the corner, "One person builds it", appears to a user who has maybe not yet opened a board.

## 3.5 Why the owner's word fits

The wizard answers KiCad's questions (settings, libraries), which a KiCad user already knows how to answer, and adds three more (look, agents, start). It never says why Kelvin is better, never shows it, never touches the three things a switcher feels first (keys, speed, their own board) and never teaches. It is correct and competent and it does nothing that Arc, Warp or Dia do in their first minute. "Very mid" is a fair description of a ported dialog with a coat of paint.

---

# Part 4. The proposal: "One screen, one board"

## 4.0 The brief in six lines

- **Who.** A KiCad veteran with years of habits, a real project on disk, and three reasons to try Kelvin: it is faster, it looks modern, it works with agents.
- **The promise of the first minute.** Your KiCad came with you, your board is open, and it was quick.
- **The budget.** One decision, 45 seconds to the user's own board, 90 seconds at worst.
- **The proof.** On the user's file: the time the board took to open, the time the checks took, and one agent doing one real thing.
- **What it never does.** Ask about colours, library table modes or updates before a board is open. Play anything the user did not start (the film, if kept, runs while Kelvin scans and ends on any key). Ask for a star before a win. Send data anywhere.
- **The principle behind it.** The first run is a migration plus a first win, not a tour (Part 2: P1, P2, P8, P10).

## 4.1 The first minute and the first week at a glance

| When | What the user sees | What the user does | What Kelvin does |
| --- | --- | --- | --- |
| 0 to 2 s | The window opens on a quiet screen with the wordmark | nothing | Looks for KiCad settings folders, reads recents and counts parts |
| 2 to 20 s | "We found your KiCad." One screen with six parts and the last boards as pictures | Reads, maybe flips a switch, presses Enter | Nothing is written yet |
| 20 to 25 s | Rows turn into ticks as the parts arrive | nothing | Copies settings, keys, colours, tables, variables; builds an import report |
| 25 to 30 s | The user's last board draws | nothing | Opens the board, records the open time |
| 30 to 60 s | A receipt: "sensor-hub opened in 0.38 s" and a "Run checks" button | Clicks it, or pans and zooms | Runs DRC, shows the time and the first violation |
| Minute 2 to 5 | The agent bar offers to connect the agent found on the computer | One click, then one prompt | Writes agent config on consent, runs a read-only review, shows ghosts to accept |
| Day 1 to 7 | A five-item "Your first week" card on the welcome screen; calm hints; a "Coming from KiCad" page | Works normally | Ticks items as they happen; caps hints; logs locally |
| Day 7 and later | A short shortcut report; setup reachable from the palette | Optional | Offers re-import when a new KiCad version appears |

## 4.2 Moment 1: launch and scan (0 to 2 s)

**What the user sees.** The window opens on the screen the rest of the app uses (the welcome layout with the wordmark), not on a four-step wizard. The status line reads "Looking for your KiCad…".

**What Kelvin does.** `previous_version_paths()` (exists) lists KiCad 10.0, 9.0, 8.0 and the Kelvin folder. For each one it counts what is inside (extend `source_contents`, which already counts libraries and recent projects): custom hotkeys (lines in `user.hotkeys`), colour themes (`colors/*.json`), library tables with rows whose folder is missing, `environment.vars` entries, recent projects that still exist on disk. It reads recents from `kicad.json` `system.file_history`. All reads, no writes. Budget: under 500 ms; the reads are a handful of small files.

**The film.** The intro film (`intro.rs`) stays as an option, not a default. Plainest: drop it from the first run and keep it on the website. If the owner wants it: play it only while the scan takes more than 400 ms, never longer than the scan plus the film, and any key ends it. Never gate the migration screen on it.

**Edge states.** No KiCad found: go to 4.3b. Settings folder not readable (macOS asks for access to `~/Library/Preferences`): show "Kelvin cannot read the KiCad folder. Allow access, or choose the folder yourself." with a Choose folder button (the existing `start_wizard_browse`).

**Time.** 1 to 2 s, no user action.

## 4.3 Moment 2: "We found your KiCad" (the one screen)

**The idea.** Replace Welcome, Your KiCad, Agents and Start with one page. It is a checklist of what comes with the user, and under it, the boards they can open next. One primary button does the migration and opens the board.

### 4.3a Layout and exact copy (KiCad found)

```
kelvin                                                       [Search or run a command  Ctrl K]

We found your KiCad.
Bring it over in one click. Your KiCad folder is only read, and you can undo any part later.

KiCad 10.0   (used 2 days ago)      KiCad 9.0                       Use another folder…

  [on]  Settings        Grid, units, mouse and display options.
  [on]  Keys            37 keys of your own on top of KiCad's. Kelvin will use KiCad keys.
  [on]  Colours         2 colour themes: Dracula, Work. Boards will use Work.
  [on]  Libraries       14 symbol and 22 footprint libraries.  2 point to missing folders.   See which
  [on]  Paths           3 paths of your own: KICAD_USER_3D, MY_PARTS, VENDOR.
  [on]  Recent boards   9 found. 3 have moved or were deleted.

Open next
  ( sensor-hub )   ( motor-driver )   ( usb-c-breakout )   ( synth-voice )   ( … )   Open another…
    picture          picture            picture              picture
    1,125 parts      63 parts           48 parts             210 parts
    10 layers        2 layers           2 layers             4 layers
    edited 2 days ago

[ Bring it over and open sensor-hub ]     Start fresh        Esc leaves everything as it is

Nothing leaves this computer. KiCad keeps working as before.
```

Notes on the copy.
- The title is a statement of fact. It says what Kelvin did without asking.
- The lead repeats the one promise that the research says people need before they accept an import: it is read only and reversible (P5, items 26, 39, 41).
- Row names are KiCad's own words ("Settings", "Libraries", "Paths") (P15). "Keys" is new here on purpose: it is the part the current wizard drops.
- Every row shows a count taken from the user's own folder (P2, P3).
- "Libraries" tells the user how many tables point to a missing folder. That is where KiCad 10 users get hurt (item 45). "See which" opens a list with the table name, the path and a "Fix path" button that opens Preferences on that row.
- The primary button names the board, so the user knows the next sight on screen is their own work.
- "Start fresh" is the only other choice. Esc is the same as Start fresh. Nothing on this screen blocks opening a board (P6, P7).
- Switches are real switches (accessible role: switch, with a label per row). Turning off "Libraries" makes Kelvin use the stock tables (the current "The standard KiCad libraries" mode). The three-way library choice disappears from the first run; it moves to Preferences.
- Appearance is not asked. Kelvin follows the system. The choice stays in Preferences and as a one-line hint after the first board (4.7, H9).

**The pictures.** Up to five recent boards drawn with `plate::draw`, the same renderer that `project_manager/welcome.rs` already uses for recents. Facts under each: footprint count and copper layers (as `view_start.rs` already prints for demos). Boards that no longer exist are not shown; the Recent boards row says how many were skipped. Pictures draw in the background (as `welcome.rs` does); the screen is usable before they appear.

**Multiple versions.** The chips choose the source (KiCad 10.0 default, then 9.0). Changing the chip updates every count. If a Kelvin folder from an earlier run exists, it appears as "Kelvin (this computer)" and is never the default.

**Time.** 10 to 20 s of reading and one Enter. The page has one decision.

### 4.3b Layout and copy (no KiCad found)

```
Open a board to begin.
Drop a .kicad_pro or .kicad_pcb file here, or choose one.

          [ Drop a project here ]            Open…   Look for KiCad in another folder…

No KiCad settings were found, so Kelvin starts with its own.
Or try a demo:   ( pic_programmer  63 parts, 2 layers )   ( jetson-agx-thor-baseboard  1,125 parts, 10 layers )   New project
```

The user without KiCad (or one on a new machine) gets the same promise: a board in seconds. The demo is the fallback, with the Jetson board as the speed showpiece (the README's 0.38 s load).

### 4.3c What Kelvin does on the primary button

1. Starts the import in the background with a visible per-row state: each row shows a spinner, then a tick or a note. Budget 1.5 s; Nielsen's 1 s limit (item 4) says the rows must move at once, so the first tick appears within 100 ms.
2. Runs the engine's `finish_settings` / `finish_libraries` with the chosen parts, returns a `MigrationReport` (4.4), stores it, and writes the keymap choice.
3. Opens the chosen board (`project_manager::open`), recording the time from the press to the first drawn frame.
4. Shows the import report as a one-line toast with a button: "Brought over 5 of 6 parts. 2 libraries point to missing folders. See report." The report is a plain list (4.4) and stays in Preferences.

**Plainest version.** One screen, six rows with counts, "Bring it over and open <last board>", "Start fresh". No pictures (text list of boards as today), no per-row switches (all or nothing), the report is a toast listing failures. This is the minimum that fixes the owner's complaint and removes the four-page wizard.

**Ambitious version.** Per-row switches, pictures, "See which" with path fixing, a colour theme preview (4.4), and a side-by-side "Keys" preview that shows five of the user's custom keys in Kelvin's chips.

## 4.4 The migration, exactly

This is what KiCad's files allow, read from `~/kelvin-ref/kicad` and from the structure of a real KiCad 10 settings folder (keys only).

The settings folder is `~/Library/Preferences/kicad/<major>.0` on macOS, `%APPDATA%/kicad/<major>.0` on Windows, `~/.config/kicad/<major>.0` on Linux (`common/paths.cpp`, `PATHS::GetUserSettingsPath`; Kelvin's own is the same with `kelvin` for `kicad`, `engine/src/project/open.rs`, `user_settings_dir`). KiCad itself copies a previous version's folder with a directory walker (`common/settings/settings_manager.cpp`, class `MIGRATION_TRAVERSER`): all files except `installed_packages.json` and `*.hotkeys`, and optionally the two library tables, descending only into `colors` and `3d`. Kelvin's port does the same.

| What | Where it lives in KiCad | Can it come over | How, and the catch |
| --- | --- | --- | --- |
| Preferences: units, language, mouse and pan, auto-pan, scroll direction, working directory, text editor, PDF viewer, auto-backup | `kicad_common.json` (`system.*`, `input.*`, `appearance.*`, `auto_backup.*`, `session.*`, `spacemouse.*`, `git.*`) | Yes, today (copied as a file) | The copy is a straight file copy; unknown keys are kept. Not verified here: which of these keys Kelvin's UI reads at all. |
| Per-editor settings: grids, snap, editing options, display, default line widths and text sizes | `eeschema.json`, `pcbnew.json`, `fpedit.json`, `symbol_editor.json`, `3d_viewer.json`, `cvpcb.json` (`window.grid`, `editing.*`, `drawing.*`, `pcb_display.*`) | Yes, today (copied) | Same note. Window positions (`window.pos_x`, `aui_state`) come along and may not suit a new screen; ignore `window.*` for placement. |
| Colour themes | `colors/*.json`, chosen by `appearance.color_theme` in `kicad.json`, `eeschema.json`, `pcbnew.json` | Yes, the folder is copied today | The wizard copies the files; whether a board then draws in "Work" depends on Kelvin reading `color_theme`. Needs a check. Offer both on the screen: "Boards use: Kelvin's colours / My KiCad theme (Work)". |
| Custom hotkeys | `user.hotkeys`, a text file; one line per action, three tab-separated fields: action name, primary key, secondary key (`common/hotkeys_basic.cpp`: `ReadHotKeyConfig`, `WriteHotKeyConfig`) | **Not today** | KiCad's migration skips `*.hotkeys` on purpose ("no way to resolve conflicts"). For Kelvin the target folder is new, so there is nothing to conflict with: copy `user.hotkeys` when no file exists in Kelvin's folder. Kelvin already reads it when the KiCad keys are active (`shell/keymap.rs`, `kicad_hotkeys`). Needs a `docs/deviations.md` entry and the orchestrator's decision (rule 37 in `docs/briefs/lanes.md`). Pre-KiCad-6 files `eeschema.hotkeys` and `pcbnew.hotkeys` are a different format (`ReadLegacyHotkeyConfigFile`); skip them. |
| Library tables | `sym-lib-table`, `fp-lib-table`, `design-block-lib-table` (S-expression: `(sym_lib_table (version 7) (lib (name ..) (type ..) (uri ..) (options ..) (descr ..)))`) | Yes, today (mode "Import") | The catch is in the `uri`: it points at `${KICAD9_SYMBOL_DIR}`-style variables and at user folders. Item 45 shows KiCad 10 renaming library extensions and per-version variables. Count rows whose expanded path does not exist and tell the user before the board opens, not after. Check that Kelvin expands `KICAD9_*` to the stock folder as KiCad does (the forum says KiCad resolves older versions' variables). |
| Path variables | `kicad_common.json` `environment.vars` (user variables like `KICAD_USER_3D`) | Yes, with the file | Show the names and values in "See which". |
| Recent projects | `kicad.json` `system.file_history` (also `system.open_projects`; per-editor `file_history` in `eeschema.json` and `pcbnew.json`) | Read today for display (`recent_projects`); not written into Kelvin's recents | Write them into Kelvin's recent list so the welcome screen after setup shows the same boards. Filter missing files. |
| Custom toolbars | `toolbars/kicad-toolbars.json`, enabled by `appearance.custom_toolbars` | **Not today** (the traverser ignores any folder but `colors` and `3d`) | Later. Only useful if Kelvin's toolbar model matches. |
| 3D model folder and search paths | `3d/` and `system.extra_3d_search_dirs` in `kicad_common.json` | Folder copied; paths with the file | Report missing models (KiCad pains item 16). |
| Plugins and PCM packages | `installed_packages.json`, `3rdparty/` | Skipped by KiCad itself | Say so in the report: "Plugins stay in KiCad." |
| Projects | `.kicad_pro`, `.kicad_sch`, `.kicad_pcb`, project-local `sym-lib-table` and `fp-lib-table`, `.kicad_prl` | Nothing to import: Kelvin opens and saves them as KiCad does | This is the strongest fact of the product; say it once, plainly, on the screen: "Your projects are not converted." |

**The report** is a list in this shape (engine returns it; the app shows it):

```
Brought over from KiCad 10.0
  Settings      7 files
  Keys          37 custom keys
  Colours       2 themes
  Libraries     14 symbol, 22 footprint tables.  2 point to folders that are missing:
                  MY_PARTS   /Users/…/parts/sym      not found   [Fix path]
                  VENDOR     ${VENDOR}/fp             variable VENDOR is not set
  Paths         3 variables
  Recent boards 6 added.  3 were not found on disk.
Left in KiCad   Plugins and packages, custom toolbars
Undo            Remove what was brought over   |   Bring it over again
```

**Undo and redo.** Keep the first-run source copy list (files written) in the ledger so "Remove what was brought over" deletes only those files, restoring Kelvin's defaults, and "Bring it over again" reruns the import (P5, P19). The KiCad folder is never touched; test by a checksum.

**Plainest.** Keep today's directory copy, add `user.hotkeys`, return the list of files copied and the errors (stop discarding the result), print a one-line report.

**Ambitious.** Per-part switches, a "Keys" preview, colour theme preview, missing-library repair with variable suggestions, and Warp's second step: offer to have the agent look at what did not come over and propose the fix as a diff (4.8).

## 4.5 Moment 3: your board, and the proof of speed (25 to 60 s)

**What the user sees.** The board draws. A small receipt sits at the bottom left, outside the canvas, and fades after 8 seconds unless hovered:

> sensor-hub opened in 0.38 s. 1,125 parts, 10 layers.   [ Run checks ]

When the user presses Run checks (or the check key):

> Design rules checked in 1.8 s. 12 violations. Click one to go to it.   [ About these times ]

"About these times" opens a short sheet with the repository's own scoreboard line ("On KiCad's own demo boards, Kelvin finished each of 138 measured jobs faster than KiCad 10.0.8; a whole job took a median of 0.135 of KiCad's time") and the machine's numbers. It does not claim a KiCad time on the user's file. That claim, if made, must be measured on the user's file (see 4.5c).

**Why this works.** It is the only place in the whole first run where the user's own file proves the promise. The numbers are Kelvin's own, honest and cheap. The research item that says why: the value must be shown through use, on the user's own task (items 11, 25).

**What Kelvin does.** Record `t0` at the press of the primary button and `t1` at the first drawn frame of the board; show `t1 - t0` and the board facts. Record the DRC duration the engine already measures for its scoreboard (README: the Jetson run, 1.83 s). Both go in the local ledger (4.10).

**Edge states.** A board that takes more than 1 s to open shows that work is running; past 10 s it shows a progress bar with real counts and a Cancel (Nielsen's limits, item 4). The same applies to DRC. If the board has zero violations: "Design rules checked in 0.4 s. No violations." (a real pleasure moment, design bar: "a board that becomes clean in DRC").

### 4.5c The ambitious variant: a race on the user's file

Time Kelvin against the user's own KiCad on a copy of their board, with their consent: "Compare with your KiCad? Runs `kicad-cli` on a copy and shows both times." This is the strongest proof possible and the riskiest. `AGENTS.md` says the only runtime contact with KiCad is `kicad-cli` inside `xtask`, so this needs an explicit owner decision, a private settings folder per the project's `kcli` rules, a timeout, and a copy of the project (two KiCad processes on one project hang). Size L. Not for the first release.

## 4.6 Moment 4: keys and vocabulary (the bridge)

**The setting.** After an import with keys, the KiCad keymap is on by default and stays on: `Keymap::new(Preset::Kelvin)` at `shell/mod.rs:775` becomes a read of a saved preset; `Action::SwitchKeymap` writes it. Status text in the corner of the board shows it for the first session ("KiCad keys. Alt K switches."), not a toast. The user does not meet the Kelvin key set unless they choose it, which removes the dip for the first day (P4, P21; Scarr et al., item 49).

**Vocabulary bridge: one table, generated.** Kelvin has ported KiCad's action table (`find_action`, `get_friendly_name`, the `ROWS` in `shell/keymap.rs`). From it, produce at build time a table of: KiCad action name, KiCad menu path, KiCad default key, the user's key (from `user.hotkeys`), the Kelvin command and its Kelvin key. This table serves three surfaces at once:
1. The command palette alias index: typing "Update PCB from Schematic", "Fill all zones" or "Edit > Find" finds the command, and typing a key such as "X" or "Ctrl+Shift+F" finds what it does. (P14)
2. The "Coming from KiCad" page (4.9), searchable.
3. The hint text: "X starts this" shows the key of the active keymap.

Because the table is generated, it cannot drift from the code. Sizes in 4.12.

**Plainest.** Persist the keymap choice and make KiCad keys the default when keys were imported. Add the KiCad menu names to the palette index.

**Ambitious.** The Scarr et al. approach (item 49): a calm, one-time note when the user does with the mouse what a key does ("X routes. You pressed the toolbar button 3 times."), with the user's own key.

## 4.7 In context: hints at the moment of need

Rules (P12, items 7, 37, 49):
- A hint is short (one line), sits beside the thing it is about, never over the canvas centre, never modal, goes away on any key or after 6 seconds.
- At most one hint per 10 minutes and three per session. Each hint is shown at most 3 times, or until the user does the thing.
- One switch in Preferences, "Hints", turns all of them off and a second resets them.
- Hints never carry information that is only available there.
- Counters live in the local settings file (`kelvin.json`, same place as `support` counters in `support.rs`).

The catalogue (exact copy, trigger, cap):

| ID | Trigger | Copy | Cap |
| --- | --- | --- | --- |
| H1 | The first 3 times a tool is chosen by click and has a key | "X starts this. Esc leaves it." (the key of the active keymap) | 3 per tool, 3 tools |
| H2 | Third time the user opens a menu for a command the palette also finds | "Press Ctrl K and type part of the name." | once |
| H3 | First DRC finishes with violations | "Click a violation to go to it. The list stays open while you fix." | once |
| H4 | First switch between schematic and board | "Schematic and board are views of one window." | once |
| H5 | First save | "Saved in KiCad's format. KiCad can open this file." | once |
| H6 | First agent change is accepted | "Ctrl Z undoes the whole change in one step." | once |
| H7 | First time a library is missing when placing | "This library points to a folder that is missing. Fix path." | each time, it is an error |
| H8 | First launch after import, after 2 minutes of work | "Kelvin follows your system's light or dark setting. Change it in Preferences." | once |
| H9 | Day 3, after 100 or more tool clicks with keys available | "You used the toolbar 112 times. Keys for the three you use most: X, M, R." | once per week, max 2 |

H1 is the pointer hint that `docs/polish/principles.md` section 4 already asks for and that I found no code for. H7 is an error message with an action, not a hint.

**Plainest.** H1, H3, H5 only. **Ambitious.** All of them plus the weekly shortcut report.

## 4.8 The agent moment

**Where it moves.** Out of the wizard (the agents page is 164 lines of competent code that teaches plumbing before the user has a reason), into the first minute the agent is useful: after a board is open.

**Step 1: the offer.** After the first board is on screen and at least one agent client is found (`survey`, exists), the agent bar (`Ctrl J`) shows one quiet chip, not a dialog:

> Claude Code is on this computer.  [ Connect it ]

**Step 2: consent that shows its work.** Connect opens a small sheet listing what will change, with the real file names the code already knows (`In ~/.claude.json and a skill in ~/.claude/skills/kelvin`) and a diff view for each file (Warp's "show me a diff before applying", item 26). Buttons: "Connect" and "Not now". "Not now" hides the chip for this session and puts "Connect an agent" in the palette. If a different kelvin entry exists, the sheet shows the existing line and the Replace button, as today.

**Step 3: one real task.** After Connect, the bar prefills a read-only prompt:

> Review this board. List the three most important problems and show me where they are.

The user presses Enter. The agent works through Kelvin's tools. Each problem appears in the bar with a "Go to" that flashes the item on the canvas (cross-probing already exists). Time: 30 to 90 s depending on the agent. This is Wroblewski's "people observe, then refine" (item 12) on the user's own data.

**Step 4: a change they can refuse.** The bar then suggests a second prompt that edits: "Fix the first one." The result arrives as a proposal (a ghost) with Accept and Reject. Accepting is one undo step. The wizard's own words describe this behaviour ("Each change arrives as a proposal that you accept or reject"); it should be the user's first experience of it rather than a sentence.

**If no agent is found.** "No agent was found. Kelvin works without one. To add one later, open the palette and type 'Connect an agent'." plus the attach line `kelvin mcp --attach` with a Copy button, as the current page has. Do not nag again.

**Plainest.** A palette command "Connect an agent" opening the existing agent list in a sheet, and the chip. No prefilled task.

**Ambitious.** The guided read-only review above, with the agent's attention shown on the canvas (a moving outline on the item it reads) and a "what the agent changed" list after.

## 4.9 Learning in context, and the front door that stays open

**"Coming from KiCad" page.** Reachable from the Help menu, the palette ("Coming from KiCad"), and a footer link on the welcome screen. One scrolling page, searchable, with sections:
1. "Your files": the same files, nothing converted, how to open a project in KiCad ("File > Open in KiCad" if it exists, otherwise reveal in Finder).
2. "Your keys": the generated table (4.6): KiCad action, your key, Kelvin command.
3. "Words": where KiCad's windows and menus went (one window with views; Update PCB from Schematic; Plot is under …). Generated from the same table plus a short hand-written list of five things that behave differently.
4. "Better, and measured": three rows with real numbers from the scoreboard (DRC on the Jetson board 48.8 s to 1.83 s; load 7.14 s to 0.38 s; whole job median 0.135 of KiCad's time).
5. "Undo": remove what was brought over; bring it over again.

**Empty states that teach** (P13). Every empty surface gets a sentence and a button (items 2, 6, 15):
- No project open (welcome): "Open a board to begin." with Open and the recent boards.
- Empty board: "This board has no parts yet. Add a footprint from the schematic with Update PCB from Schematic." with the button.
- Library chooser with no results: "No match for 'xyz'. Search by value, footprint or description." with a clear button.
- No agent: as in 4.8.
- No DRC run yet: "Not checked yet. Run checks." with the button.
- Clean DRC: "No violations."

**The first-week card.** On the welcome screen (and nowhere else), a compact card:

> **Your first week**   ○ Open your board  ○ Run the checks  ○ Move something with your own keys  ○ Find a command with Ctrl K  ○ Ask an agent to review it
> Hide

Items tick themselves when done in normal use (counters in the local file). The card is the VS Code walkthrough pattern (item 8) and a checklist-style prompt (item 18: checklist-triggered tours finish at 67%). It hides itself when all five are done, and "Hide" removes it for good. Five items, each a verb.

**Re-entry.** Never a dead end (P19, items 5, 38):
- Palette: "Setup: bring in KiCad settings again", "Setup: show the first-run screen", "Coming from KiCad", "Connect an agent", "Reset hints".
- Preferences gets a "KiCad import" page: last report, bring over again, remove what was brought over.
- When a newer KiCad folder appears (for example 11.0), the welcome screen shows once: "KiCad 11.0 settings were found. Bring them over?" (Raycast treats its own major upgrade as a migration, item 38).
- `StartWizard::new` currently returns `None` unless the settings are invalid; the new screen must be callable whenever the user asks.

## 4.10 What is measured, to know it works

Kelvin sends no usage data (the start page says so, and it is a promise). So measurement is local first, shared only on the user's action.

**The ledger.** A local file `onboarding.json` next to `kelvin.json`, written with `atomic_file::write` like the other settings. Fields (all timestamps in ms since first launch):

- `found_kicad` {versions, counts per part}, `import_choice` {part on or off}, `import_report` {copied, skipped, failed}
- `first_board` {ms since launch, is_own, open_ms, parts, layers}
- `first_check` {ms, duration_ms, violations}
- `keymap` {active, hotkeys_imported}
- `hints` {id, shown, acted}
- `agent` {found, connected, first_review, first_proposal_accepted}
- `skips` {where}, `reopened` {from palette or help}
- `sessions` {count, days active in week 1}

**Share.** Help has "Share my setup report": it writes the ledger as plain text for the user to read and attach to an issue or send. Nothing is sent by the app (the project's network rule, `AGENTS.md`: no scene and no test reaches the network; `network-check` is a merge gate).

**Targets** (my proposals, not facts; chosen to be hard enough to mean something, and each tied to a rule in Part 2):

| Measure | Target | Rule |
| --- | --- | --- |
| Median time from first launch to own board drawn | 45 s, worst case 90 s | P1 |
| Share that accept the import when KiCad is found | 85% or more | P2, P3 |
| Share of first sessions that open their own board, not a demo | 75% or more | P8 |
| Share that run a check in session one | 60% or more | P9, P10 |
| Hotkeys: share of imported-key users still on KiCad keys on day 7 | 80% or more | P4 |
| Hints: share dismissed within 2 s (a sign of annoyance) | below 30% | P12 |
| Agent: of those with an agent on the machine, share that connect in week one | 40% or more | P10 |
| Activation (my definition): own board open and one check run or one edit made, in session one | 60% or more | P9 |
| Day-7 return | 50% or more | Lenny, item 22: activation should predict retention 2x |

**The proof that matters, before release.** A stopwatch study. Five KiCad veterans on a clean Mac, their own project on a stick, think-aloud, no help. Record time to own board, count of questions asked, the keys that surprised them, and what they say they will tell colleagues. A first run is "done" when four of five reach their own board in under 90 seconds with no help and none of them reaches for the search for a KiCad command they cannot find. Five is the usual number for finding the big problems; this study is for the big problems.

## 4.11 The plain version and the ambitious version, together

| Moment | Plainest | Ambitious |
| --- | --- | --- |
| Launch | Scan quietly, no film | Film only while the scan runs, ends on any key |
| Migration screen | One screen, six rows with counts, one button, "Start fresh" | Per-part switches, pictures, "See which" repair, colour preview, keys preview |
| Keys | Copy `user.hotkeys`, persist the preset, default to KiCad keys when imported | Calm "you did this by mouse" notes in the user's own keys |
| Report | One-line toast and a list in Preferences | Undo per part; agent offers fixes as a diff |
| Speed | "opened in 0.38 s", "checked in 1.8 s" | A side-by-side race with the user's KiCad (needs owner approval) |
| Agent | Chip and palette command | Guided read-only review, ghost proposal, canvas attention |
| Hints | H1, H3, H5 | H1 to H9 and the weekly report |
| Learning | "Coming from KiCad" page | Generated bridge from the action table in four surfaces |
| First week | Card of five items | Day-3 and day-7 notes |
| Measure | Local ledger | Opt-in share, plus the five-veteran study |

## 4.12 The ten changes that matter most

1. Replace the four wizard pages with one "We found your KiCad" screen that imports and opens the user's last board on one click.
2. Bring custom hotkeys over (`user.hotkeys`), make KiCad keys the default for importers, and save the keymap choice across launches.
3. Give each part its own switch and a visible import report; stop discarding the migration result (`let _ = ...` in `finish_settings`).
4. Show the user's own boards as pictures with facts, not as text rows, and preselect the most recent.
5. Prove speed on the user's file: "opened in 0.38 s", "checked in 1.8 s", with the scoreboard link and no claim about KiCad's time on their file until the owner decides on a race.
6. Move agent setup out of the wizard to the first moment an agent is useful, with the written diff, a read-only first review and a proposal the user accepts.
7. Drop the appearance and library-table questions from the first run (follow the system; choose the library mode from what was found; report broken tables).
8. Make the palette and a "Coming from KiCad" page speak KiCad's words, generated from the ported action table so they cannot drift.
9. Add calm, capped, in-context hints and a five-item first-week card that ticks itself.
10. Make the first run reopenable, record it locally, and test it with five KiCad veterans before release.

## 4.13 Build list: first release and later

Sizes follow the audit brief: S under 50 lines, M under 300, L more. E = essential for the first release. L = can wait.

| # | Item | E or L | Engine work | App work | Size |
| --- | --- | --- | --- | --- | --- |
| 1 | One screen "We found your KiCad" replacing four pages | E | `SourceContents`: add counts for hotkeys, themes, missing library tables, user variables | New view in `start_wizard/` reusing `option_row`, `Option_`, `plate::draw`; collapse `Page`; keep `Agents` code for item 7 | M |
| 2 | `MigrationReport` instead of `let _ =`; report view; undo list | E | `finish_settings` and `SettingsManager::migrate_from_previous_version` return per-file results, written file list | Toast plus Preferences "KiCad import" page | M |
| 3 | Copy `user.hotkeys` on first import | E | One branch in the migration, only when the target folder has no file; a `docs/deviations.md` entry; orchestrator decision (rule 37) | none | S |
| 4 | Persist and default the keymap preset | E | none | `shell/mod.rs:775` reads a saved preset; `Action::SwitchKeymap` writes it; import sets KiCad when keys came | S |
| 5 | Per-part switches | E (or plainest: all or nothing) | Migration takes a set of parts | Row switches | S to M |
| 6 | Recent boards as pictures with facts, preselected | E | none (reads `file_history`) | Reuse `welcome.rs` `plate::draw` and `view_start.rs` facts | S |
| 7 | Agent moment: chip, diff sheet, palette command, prefilled review prompt | E | none | Reuse `Agents`, `survey`, `connect`; chip in agent bar; diff view; prefilled prompt | M |
| 8 | Receipt "opened in X s" and "checked in Y s" | E | Expose load and DRC durations (they exist for the scoreboard) | Receipt widget, 8 s fade | S |
| 9 | Drop appearance, library mode and update announcement from the first run | E | Pick library mode: import if tables valid, else stock | Remove `Welcome` page; "Follow the system" default; one hint H8 | S |
| 10 | Reopen and re-import: palette commands, Preferences page, new-KiCad-version offer | E | `StartWizard::new` callable when settings are valid | Palette actions; welcome banner | M |
| 11 | Palette KiCad aliases and key search, generated from the ported action table | E (the alias part) | Table generator over the existing action rows | Palette index | M |
| 12 | Local ledger `onboarding.json` and "Share my setup report" | E | none | Counters in the app, write via `atomic_file` | M |
| 13 | Empty-state pass (six surfaces) | E | none | Copy and a button each | M |
| 14 | Library health check: count tables whose expanded path is missing; "Fix path" | E | Expand `${KICAD9_*}` and user variables, test existence | "See which" list | M |
| 15 | Hint engine with H1 pointer hint, H3, H5 | L (H1 is already a stated rule in `principles.md`) | none | Pointer-side widget, counters, off switch | L |
| 16 | Hints H2, H4, H6 to H9 and weekly shortcut report | L | none | Triggers, copy | M |
| 17 | First-week card on the welcome screen | L | none | Card, five counters | M |
| 18 | "Coming from KiCad" page, generated | L | Table generator (shared with item 11) | One page, search | M |
| 19 | Colour theme choice in the import (Kelvin or "my KiCad theme") | L | Check that `color_theme` is honoured | Row control | S to M |
| 20 | Toolbar migration (`toolbars/kicad-toolbars.json`) | L | New copy and a mapper | none until Kelvin has custom toolbars | M |
| 21 | Guided agent review with canvas attention | L | MCP events for what the agent reads | Outline on item, change list | M to L |
| 22 | Race against the user's KiCad with `kicad-cli` | L, needs owner decision | Private settings folder, copy of the project, timeout | Consent dialog, side-by-side bars | L |
| 23 | Intro film as opt-in during the scan | L | none | `intro.rs` start rule | S |
| 24 | Five-veteran study | E (before release) | none | none (a protocol) | process |

**Decisions the owner must make** (they cannot be settled in code):
1. Is copying `user.hotkeys` an allowed deviation from KiCad's migration? (`AGENTS.md`: deviations only where KiCad "loses or corrupts the user's work"; recommended yes, and record it.)
2. May the app ever run `kicad-cli`? (`AGENTS.md` says only `xtask` does. Needed only for item 22.)
3. Does the intro film stay in the first run? (Recommended: opt-in at most.)
4. The wording "Nothing leaves this computer" is true today; confirm that the local ledger and the update check (once a day to GitHub) keep that wording honest, or say "Kelvin checks GitHub once a day for a new version" on the same screen.

## 4.14 What I did not verify

- I did not run the app. The snapshots are the owner's scripted ones; the behaviour described from them was cross-read against the code, not observed live.
- I did not check whether Kelvin reads `appearance.color_theme` from `kicad.json` or `pcbnew.json` (item 4.4, colours) or which `kicad_common.json` keys the UI honours.
- I did not check that Kelvin expands `${KICAD9_*}` library table variables to the stock folder (item 14 in 4.13).
- The speed numbers in the copy come from `README.md` (0.38 s load and 1.83 s DRC on the Jetson baseboard, 138 of 138 jobs, median 0.135). The copy shows the user's own numbers, not these.
- The activation targets and the five-veteran pass mark are proposals, not findings from the research.
- Competitor details outside the fetched pages (Arc's first-run film in particular) are not claimed.
