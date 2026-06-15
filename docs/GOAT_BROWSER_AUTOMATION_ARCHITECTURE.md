# GOAT Browser Automation Architecture (Phase 11 Planning)

## 1. Browser Tool Goals
- Enable agents to navigate web pages to research documentation, APIs, and libraries.
- Allow deep, multi-tab research workflows for gathering information.
- Enable extraction of structured data, tables, and links.
- Capture screenshots for verification of visual bugs or UI designs.
- Export pages to PDF/images as artifacts.
- Compare options and prices across multiple domains.
- Safely organize tabs and bookmarks for extended context.

## 2. Non-Goals
- We will NOT implement autonomous credential management or silent logins.
- We will NOT build tools to bypass CAPTCHAs, bot protections, or terms of service intentionally.
- We will NOT implement silent background browsing that executes state-modifying actions on the web without explicit consent.
- We will NOT handle financial transactions, e-commerce checkouts, or payment flows.

## 3. Safety Model & ApprovalGate Requirements
Browser automation introduces vast new attack vectors and privacy concerns. GOAT's fail-closed philosophy extends directly to the web.
- **ApprovalGate Integration:** ANY action that mutates state on a website (submitting a form, clicking a destructive button, file uploads) is classified as HIGH/CRITICAL risk and requires explicit user approval.
- **Local-First State Policy:** Cookies, local storage, and session data are ephemeral and confined strictly to the `~/.local/share/goat/browser_sessions` directory. They are never transmitted back to an LLM provider or uploaded anywhere.
- **Credential Policy:** Passwords, API keys, and sensitive PII are never recorded in `MEMORY.md`. 
- **Form Submission Policy:** Filling forms is high risk; clicking submit requires explicit user Y/N confirmation.
- **Screenshot/Export Policy:** Taking screenshots of authenticated pages triggers a localized warning about sensitive content redaction before the screenshot is embedded into an LLM context.
- **Audit Logging:** Every URL visited, button clicked, and screenshot taken is securely appended to `~/.local/share/goat/tool-audit.log`.

## 4. Capability Model & Metadata
Browser actions will integrate as specialized tools within the `ExtensionRegistry` or native `CommandRegistry`. The Phase 11.1 implementation introduced structural metadata models without execution logic.

### Core Models
- **`BrowserActionKind`**: Represents the canonical action (Navigate, Click, Fill, ExtractText, Screenshot, etc.) independent of backend driver.
- **`BrowserCapability`**: Extends `ToolCapability` for specific UI interactions.
- **`BrowserSessionSpec`**: Orchestrates multi-tab research memory state.
- **`BrowserTabSpec`**: Defines an isolated window context.
- **`BrowserArtifactSpec`**: Manages exports like PNG/PDF/JSON.

### Execution Adapter Interface (Phase 11.2)
The execution layer strictly uses the `BrowserAdapter` trait:
- `plan_action(request) -> BrowserPreflightResult`
- `execute_action(session, tab, request) -> BrowserActionResponse`

**Crucial Constraint:** Currently, only `NullBrowserAdapter` exists. It supports capability planning and safety preflight (blocking login, CAPTCHA, payment flows). **No real browser execution exists yet.**

1. **Navigation Action (`BrowserActionKind::Navigate`)**
   - **Risk:** LOW
   - **Approval:** None (unless domain is explicitly blocklisted).
   - **Description:** Navigates the current tab to a specified URL.
   - **Fields:** `url`, `wait_for_load`.

2. **Click Action (`browser_click`)**
   - **Risk:** HIGH (State mutation possible).
   - **Approval:** Required.
   - **Description:** Clicks a DOM element.
   - **Fields:** `selector`, `text_content`.

3. **Fill Action (`browser_fill`)**
   - **Risk:** HIGH.
   - **Approval:** Required.
   - **Description:** Inputs text into a designated field.
   - **Fields:** `selector`, `value`, `sensitive` (boolean).

4. **Extract Action (`browser_extract`)**
   - **Risk:** LOW.
   - **Approval:** None.
   - **Description:** Pulls markdown, tables, or raw text from a page.
   - **Fields:** `selector`, `format` (markdown, json).

5. **Screenshot Action (`browser_screenshot`)**
   - **Risk:** MEDIUM (Information leak potential).
   - **Approval:** Required if the session is authenticated.
   - **Description:** Takes a full-page or element screenshot.
   - **Fields:** `full_page`, `artifact_name`.

6. **Monitor Action (`browser_monitor`)**
   - **Risk:** MEDIUM.
   - **Approval:** Required.
   - **Description:** Sets up a recurring check on a URL for changes.
   - **Fields:** `interval`, `condition_selector`.

## 5. Extension & MCP Integration
The browser automation layer can be powered by native drivers (e.g., Playwright/Puppeteer adapters) or via a robust MCP (Model Context Protocol) integration bridging to tools like `browser-use` or `agent-browser`. However, the ApprovalGate runs *before* the MCP RPC is executed, intercepting the request and demanding user validation for HIGH risk endpoints.

## 6. Future Implementation Phases
- Native headless browser binary management.
- Multi-tab orchestration logic.
- Vision-model integration for spatial DOM reasoning.
