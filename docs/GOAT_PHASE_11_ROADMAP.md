# GOAT Phase 11 Roadmap: Browser Automation

This document breaks down the implementation plan for Phase 11, moving from safe architecture design to tangible, approval-gated web capabilities.

## 11.1 Browser Capability Registry Models
- **Goal:** Define the Rust types and traits for browser actions (Navigate, Click, Fill, Extract) in the core `capability_registry.rs`.
- **Status:** Models registered (`BrowserActionKind`, `BrowserCapability`, `BrowserSessionSpec`, `BrowserTabSpec`, `BrowserArtifactSpec`). Execution is NOT IMPLEMENTED YET.
- **Dependencies:** None.
- **Risks:** Scope creep into execution logic before models are solidified.

## 11.2 Browser Adapter Execution Interface
- **Goal:** Define the `BrowserAdapter` trait, capability planning layer, and request models. Create `NullBrowserAdapter` and explicit preflight checks.
- **Status:** Interface implemented. `NullBrowserAdapter` enforces fail-closed preflight and does not execute. CLI `goat browser preflight` available.
- **Dependencies:** 11.1

## 11.3 Read-only Page Fetch + Extract Safety Slice
- **Goal:** Implement a headless HTTP client or simple DOM parser (e.g., using `reqwest` + `scraper`) to fetch HTML and extract markdown or tables without executing JavaScript.
- **Dependencies:** 11.2
- **Risks:** High JS-dependency websites failing to render properly.

## 11.4 Screenshot + Save Page Artifacts
- **Goal:** Integrate a headless browser backend (e.g., Playwright or via an MCP bridge) specifically configured for rendering pages and saving static PNGs or PDFs.
- **Dependencies:** 11.3, Headless environment.
- **Risks:** Resource footprint of managing Chromium/Firefox binaries locally.

## 11.5 Approval-Gated Navigation/Click/Fill
- **Goal:** Wire the active browser actions through GOAT's `ApprovalGate`. Introduce TUI prompts for any DOM mutation actions.
- **Dependencies:** 11.4
- **Risks:** User fatigue from excessive prompting. Balancing safety with usability is key.

## 11.6 Research Session Manager
- **Goal:** Build the state machine for managing multiple browser tabs and aggregating extracted context into the `MEMORY.md` or isolated research artifacts.
- **Dependencies:** 11.5

## 11.7 Deep Research Skill Pack
- **Goal:** Author the specific skills (Summarize, Compare, Extract Tables) defined in the Deep Research Skill Plan using the new capability models.
- **Dependencies:** 11.6

## 11.8 Page Monitoring Plan
- **Goal:** Introduce cron-like background polling for URL diffs, triggering TUI alerts when changes are detected.
- **Dependencies:** 11.7, Background task scheduler.

## 11.9 Dashboard/TUI Browser Status
- **Goal:** Add real-time visual indicators to the GOAT dashboard and terminal UI showing active tabs, current URLs, and pending browser action approvals.
- **Dependencies:** 11.5, TUI framework.
