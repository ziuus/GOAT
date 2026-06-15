# GOAT Deep Research Skill Plan

This document outlines the specialized skills planned for the Phase 11 deep research pack. These skills will act as recipes utilizing the underlying browser capability models.

## 1. Deep Research
- **Goal:** Traverse an initial query through multiple search engine result pages, opening links, reading documentation, and synthesizing a comprehensive report.
- **Required Browser Capabilities:** `BrowserActionKind::Navigate`, `BrowserActionKind::ExtractText`, `BrowserActionKind::ExtractLinks`.
- **Approvals:** None (read-only navigation).
- **Output:** Comprehensive markdown report placed in `~/.local/share/goat/reports`.
- **Safety:** Automatically blocklisted from clicking ads or submitting "contact us" forms.

## 2. Summarize Page
- **Goal:** Quickly read a long-form article or documentation page and distill the core points.
- **Required Browser Capabilities:** `browser_navigate`, `browser_extract`.
- **Approvals:** None.
- **Output:** Ephemeral chat summary or `.md` artifact.

## 3. Compare Sources
- **Goal:** Analyze two to three URLs side-by-side to identify discrepancies, updates, or contrasting opinions.
- **Required Browser Capabilities:** Multi-tab session control, `browser_extract`.
- **Approvals:** None.

## 4. Extract Tables
- **Goal:** Convert HTML tables into clean CSV or Markdown tables for data analysis.
- **Required Browser Capabilities:** `browser_extract` (targeted at `<table>` selectors).
- **Approvals:** None.

## 5. Find Alternatives
- **Goal:** Given a specific software tool or library, search for competing libraries, read their GitHub star counts, and compile a comparison matrix.
- **Required Browser Capabilities:** `browser_navigate`, `browser_extract`.
- **Approvals:** None.

## 6. Compare Prices
- **Goal:** Look up a specific product/API tier across multiple vendor sites to find the most cost-effective option.
- **Required Browser Capabilities:** `browser_navigate`, `browser_extract`.
- **Approvals:** None.
- **Safety Limitations:** Strict ban on adding items to cart or initiating checkout flows.

## 7. Monitor Page
- **Goal:** Check a documentation page or release log periodically and notify the user when changes occur.
- **Required Browser Capabilities:** `browser_monitor`, `browser_extract`.
- **Approvals:** Required (user must authorize the recurring background task).
- **Output:** TUI Notification or CLI alert.

## 8. Screenshot Walkthrough
- **Goal:** Navigate through a sequence of UI states and generate a slide deck or markdown artifact combining screenshots and explanations.
- **Required Browser Capabilities:** `browser_navigate`, `browser_click`, `browser_screenshot`.
- **Approvals:** Required for any clicks that navigate or mutate the DOM.

## 9. Organize Bookmarks/Tabs
- **Goal:** Curate a chaotic multi-tab research session into an organized `RESEARCH_LINKS.md` artifact with tags and brief context.
- **Required Browser Capabilities:** Session inspection.
- **Approvals:** None.
