# GOAT Phase 11 Roadmap: Browser Automation

This document breaks down the implementation plan for Phase 11, moving from safe architecture design to tangible, approval-gated web capabilities.

## 11.1 Browser Capability Registry Models
- **Goal:** Define the Rust types and traits for browser actions (Navigate, Click, Fill, Extract) in the core `capability_registry.rs`.
- **Status:** Models registered (`BrowserActionKind`, `BrowserCapability`, `BrowserSessionSpec`, `BrowserTabSpec`, `BrowserArtifactSpec`). Execution is NOT IMPLEMENTED YET.
- **Dependencies:** None.
- **Risks:** Scope creep into execution logic before models are solidified.

## 11.2 Read-only Page Fetch + Extract
- **Goal:** Implement a headless HTTP client or simple DOM parser (e.g., using `reqwest` + `scraper`) to fetch HTML and extract markdown or tables without executing JavaScript.
- **Dependencies:** 11.1
- **Risks:** High JS-dependency websites failing to render properly.

## 11.3 Screenshot + Save Page Artifacts
- **Goal:** Integrate a headless browser backend (e.g., Playwright or via an MCP bridge) specifically configured for rendering pages and saving static PNGs or PDFs.
- **Dependencies:** 11.2, Headless environment.
- **Risks:** Resource footprint of managing Chromium/Firefox binaries locally.

## 11.4 Approval-Gated Navigation/Click/Fill
- **Goal:** Wire the active browser actions through GOAT's `ApprovalGate`. Introduce TUI prompts for any DOM mutation actions.
- **Dependencies:** 11.3
- **Risks:** User fatigue from excessive prompting. Balancing safety with usability is key.

## 11.5 Research Session Manager
- **Goal:** Build the state machine for managing multiple browser tabs and aggregating extracted context into the `MEMORY.md` or isolated research artifacts.
- **Dependencies:** 11.4

## 11.6 Deep Research Skill Pack
- **Goal:** Author the specific skills (Summarize, Compare, Extract Tables) defined in the Deep Research Skill Plan using the new capability models.
- **Dependencies:** 11.5

## 11.7 Page Monitoring Plan
- **Goal:** Introduce cron-like background polling for URL diffs, triggering TUI alerts when changes are detected.
- **Dependencies:** 11.6, Background task scheduler.

## 11.8 Dashboard/TUI Browser Status
- **Goal:** Add real-time visual indicators to the GOAT dashboard and terminal UI showing active tabs, current URLs, and pending browser action approvals.
- **Dependencies:** 11.4, TUI framework.
