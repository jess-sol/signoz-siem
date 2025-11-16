# CRUSH Application Specification

# Using skaffold

- Assume `skaffold dev` is running.
- Don't try to run `cargo run serve`, instead run cargo check or connect to backend at `http://localhost:3000`.
- Access logs for backend using `kubectl --context kind-kind logs deployment/backend`.
- Access logs for frontend using `kubectl --context kind-kind logs deployment/frontend`.
- Don't try to run `npm run dev`, instead run `npm build` or connect to frontend using `http://localhost:5173`.


This document outlines the specification for a backend Rust application and a frontend Vue.js application.

## Backend Rust Application

IMPORTANT: Before using a version, ALWAYS check if it's the latest by searching (`cargo search`). If unsure, use placeholder instead of version.

### Core Technologies
- **Web Framework**: Axum/Tower for building a REST API.
- **Database**: PostgreSQL for data storage.
- **Database Interface**: `sqlx` for asynchronous, compile-time checked SQL queries.

### Features
1.  **REST API**:
    *   Endpoints for managing "cases".
        *   `GET /api/cases` - List all cases.
        *   `GET /api/cases/:id` - Get a single case.
        *   `POST /api/cases` - Create a new case (should be triggered by Signoz alerts).
        *   `PUT /api/cases/:id` - Update a case (e.g., change status, add notes).
        *   `DELETE /api/cases/:id` - Delete a case.
    *   Endpoints for managing "rules".
        *   `GET /api/rules` - List all rules.
        *   `GET /api/rules/:id` - Get a single rule.
        *   `POST /api/rules` - Create a new rule.
        *   `PUT /api/rules/:id` - Update a rule.
        *   `DELETE /api/rules/:id` - Delete a rule.
    *   Endpoints for managing "alerts".
        *   `POST /api/alerts` - Create a new alert (webhook from Signoz).

2.  **Database Schema**:
    *   `users` table (id, username, password_hash, created_at).
    *   `cases` table (id, title, description, status, created_at, updated_at).
    *   `rules` table (id, title, description, query, enabled, created_at, updated_at).

3.  **Signoz Integration**:
    *   A `signoz` module to interact with a Signoz instance.
    *   The SDK should handle authentication with Signoz.
    *   It provides functions to query for anomalous alerts and other relevant data for the dashboard.
    *   A webhook handler at `/api/alerts` to receive alerts from Signoz and create cases.

## Frontend Vue.js Application

### Core Technologies
- **Framework**: Vue.js (latest stable version).
- **Styling**: Tailwind CSS with a shadcn/ui-inspired theme.
- **UI Components**: A custom-built library of reusable Vue components.
- **Iconography**: `lucide-vue-next` for icons.
- **Routing**: Vue Router.
- **State Management**: Pinia.

### Design System & Theming
The frontend will be built using a comprehensive design system inspired by the `lovable` project. All colors, spacing, and components should adhere to these standards.

- **Theme**: Dark theme by default.
- **Colors**: Defined via HSL variables in a global CSS file and exposed as semantic names in `tailwind.config.js`.
  - `--background`: `210 30% 8%` (Primary app background)
  - `--foreground`: `210 20% 92%` (Primary text color)
  - `--card`: `210 25% 12%` (Card background)
  - `--primary`: `335 55% 65%` (Accent color for buttons, links, highlights)
  - `--secondary`: `210 20% 18%` (Secondary elements)
  - `--muted-foreground`: `210 15% 60%` (Subtle text, placeholders)
  - `--destructive`: `0 70% 55%` (Error states, delete buttons)
  - `--warning`: `35 90% 60%` (Warning indicators)
  - `--success`: `145 65% 50%` (Success states)
  - `--border`: `210 20% 20%` (Borders for cards, inputs)
- **Border Radius**: A consistent border radius (`--radius: 0.375rem`) will be used for all elements like cards, buttons, and inputs.
- **Animations**: Subtle animations for components like accordions will be used.

### Application Layout
The application will use a consistent two-part layout:
1.  **Sidebar (`AppSidebar.vue`)**:
    *   A fixed vertical navigation bar on the left.
    *   Contains links to all main pages (Dashboard, Cases, Alerts, Rules).
    *   Uses `lucide-vue-next` icons for navigation links.
    *   Has its own color scheme (`sidebar-background`, `sidebar-foreground`, etc.).
2.  **Main Content Area**:
    *   A header that displays the current page title.
    *   A main content view where the routed page component is rendered.

### UI Component Library (`src/components/ui`)
A set of generic, reusable components must be created to ensure consistency. These components will be styled using Tailwind CSS and form the building blocks of all pages.
- `Button.vue`: For all interactive actions.
- `Card.vue`: The base component for all content containers, using named slots for header, content, and footer.
- `Table.vue`: For displaying tabular data.
- `Badge.vue`: For displaying status indicators.
- `Input.vue`: For form fields.
- `Alert.vue`: For displaying important messages.
- And other components as needed, based on the `lovable/src/components/ui` directory.

### Key Pages & Features
1.  **Dashboard (`DashboardView.vue`)**:
    *   The main landing page.
    *   Displays a high-level overview of security metrics using `StatCard` components.
    *   Features charts and graphs for visualizing event data over time.
    *   The layout should be a grid of cards, similar to `lovable/src/pages/Dashboard.tsx`.

2.  **Case Management (`CasesView.vue`)**:
    *   Displays a list of security cases in a table.
    *   The table should be built using the `Table.vue` component.
    *   Users can click on a case to view its details.

3.  **Alerts (`AlertsView.vue`)**:
    *   Displays a list of active and recent alerts, also in a table.
    *   Should include filtering and sorting capabilities.

4.  **Rules (`RulesView.vue`)**:
    *   Displays a list of detection rules.
    *   Allows users to view rule details.
