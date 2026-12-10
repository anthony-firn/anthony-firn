### Anthony Firn - Lead Software Engineer

I build and run data platforms and developer tools. I'm lead engineer at **True Native Media**, a podcast advertising
company. I built and run its campaign platform: Airtable-Firestore-BigQuery syncs, daily Cloud Run data jobs and the
Terraform behind them. Outside work I build open-source developer tools, including a Rust/WebGPU engine that runs
language models from a web page. **Open to full-time remote roles.**

[Portfolio](https://www.evolvetech.dev/) | [Resume](https://www.evolvetech.dev/resume/) | [LinkedIn](https://www.linkedin.com/in/anthony-firn/) | [anthony@evolvetech.dev](mailto:anthony@evolvetech.dev)

#### Production write-ups

The production code is private, so these are write-ups.

| | |
| --- | --- |
| **[Keeping campaign data complete](https://www.evolvetech.dev/projects/campaign-data/)**<br>Production, TypeScript, Google Cloud | A campaign wouldn't confirm while its new child records sat in a sync queue. I found why, changed the repair path and checked it on the five records it had missed. Comes with a replay you can run. |
| **[Shipping the same site to two CDNs](https://www.evolvetech.dev/projects/site-delivery/)**<br>Delivery, Python, GitHub Actions, AWS | Netlify and Bunny serve identical copies of evolvetech.dev, and DNS fails over between them. Setting it up broke in two ways I didn't expect. Each now has a check, and the failover was drilled on the live site on October 22. |

#### Projects

| | |
| --- | --- |
| **[Evolve LLM](https://github.com/anthony-firn/evolve-llm)**<br>AI inference, Rust, WebGPU | Runs open language models on your own GPU from a web page, including mixture-of-experts models far larger than GPU memory. Its output is checked against Hugging Face transformers on the same weights. [Try it](https://www.evolvetech.dev/play/evolve-llm/) - [Case study](https://www.evolvetech.dev/projects/evolve-llm/) |
| **[Evolve Inbox](https://github.com/anthony-firn/evolve-inbox)**<br>Email, JavaScript, serverless | The open-source inbox that receives this domain's mail: search, attachments, sender reports, credential rotation and a typed API client, with an optional PostgreSQL backend. [Write-up](https://www.evolvetech.dev/projects/evolve-inbox/) |
| **[Apex Native](https://www.evolvetech.dev/projects/apex-native/)**<br>AI pipeline, PyTorch, 3D Gaussians | A text prompt becomes a photoreal car made of 3D Gaussians; the image, video and Gaussian models run on one laptop with a 6 GB GPU. An agent loop of judges and held-out tests decides which generated views the fit may learn from. |
| **[Take-home check](https://github.com/anthony-firn/take-home-check)**<br>Security tool, JavaScript | Helps protect developers from fake-recruiter malware scams: it scans a take-home repo for their tricks before you run it. Nothing is uploaded. [Try it](https://www.evolvetech.dev/play/take-home-check/) |

#### Experiments

Smaller projects and research, from a RISC-V core and a chip layout to apps and browser games. Each has a page on
[evolvetech.dev/experiments](https://www.evolvetech.dev/experiments/).

**Hardware and chip design**
- [firn-rv32i](https://github.com/anthony-firn/firn-rv32i): a small RISC-V RV32I core in Verilog: riscv-formal 52 of 52, 14 injected bugs caught, rv32ui 42 of 42, and FPGA place and route.
- [mini8 on Tiny Tapeout](https://github.com/anthony-firn/tt-mini8): an 8-bit CPU with a loadable program memory, taken through the GF180 Tiny Tapeout flow to a clean layout that meets 30 MHz at all nine corners. Not fabricated.
- [STM32 sensor node](https://github.com/anthony-firn/stm32-sensor-node): bare-metal STM32F407 firmware: an I2C sensor with CRC checks, touch detection and a lock-free UART console, tested in the Renode emulator.
- [kicad-semdiff](https://github.com/anthony-firn/kicad-semdiff): a semantic diff for KiCad schematics and boards, checked against KiCad itself on eight open-source boards.

**Developer tools**
- [Developer guides](https://www.evolvetech.dev/developers/): typed clients, a CLI and runnable quickstarts for the inbox and the LLM engine.
- [Evolve Hosting](https://github.com/anthony-firn/evolve-hosting): signed static app releases, verified mirrors and safe rollback.

**Apps**
- [Evolve Health](https://github.com/anthony-firn/evolve-health): free, open-source health records for you, your family and your pets, encrypted on your device. [Try it](https://www.evolvetech.dev/play/evolve-health/)
- [Open Case Law](https://www.evolvetech.dev/projects/open-case-law/): search U.S. case law, save exact passages with their sources, and keep evidence notebooks, in the browser or with a Python CLI.
- [Evolve Jobs](https://github.com/anthony-firn/evolve-jobs): checks that a job posting is still listed, and searches employer boards and the Hacker News hiring thread against a pay floor and other rules. Matches are ranked by pay and by the impact of the work. An optional extension fills standard Lever forms, then stops so you can check every answer; nothing is sent until you click Submit.
- [Fairground](https://github.com/anthony-firn/fairground): a social network with no company in the middle: posts live on relays anyone can run, an AI on your own device ranks the feed, and creators are paid directly, wallet to wallet. Reading and posting need no sign-up and no money. [Try it](https://www.evolvetech.dev/play/fairground/)

**Simulation and research**
- [Retirement Research](https://github.com/anthony-firn/retirement-research): a simulation engine that compares retirement withdrawal strategies by spendable income after tax and by how often they break.
- [Symmetry Forge](https://github.com/anthony-firn/symmetry-forge): an experimental Python toolkit for graph automorphisms and combinatorial designs, running live in the browser.
- [Emergence](https://github.com/anthony-firn/emergence): uses model validity and error claims to choose how much physics a simulation or engineering design needs, and links design domains into one solved model in the browser.

**Games**
- [Emberwake](https://github.com/anthony-firn/emberwake): a 3D action roguelike made with Godot and Blender, playable in the browser.
- [Pulse Pop](https://github.com/anthony-firn/pulse-pop): a quick touch game built with Expo and React Native for iPhone, Android and the web.

#### How I build

I build my open-source projects with AI coding agents, mainly Claude Code and Codex. I choose the problem, set the
requirements and what a project must never do, steer the design, and decide what ships; the agents write most of the
code and tests. Each project's write-up says what has been checked and what hasn't.

The source of evolvetech.dev is [evolvetech-site](https://github.com/anthony-firn/evolvetech-site).
