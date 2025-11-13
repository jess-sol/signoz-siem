# CRUSH Application Specification

This document outlines the specification for a backend Rust application and a frontend Vue.js application.

## Backend Rust Application

### Core Technologies
- **Web Framework**: Axum/Tower for building a REST API.
- **Database**: PostgreSQL for data storage.
- **Database Interface**: `sqlx` for asynchronous, compile-time checked SQL queries.
- **Authentication**: Implement token-based authentication (e.g., JWT).

### Features
1.  **REST API**:
    *   Provide endpoints for user authentication (login, logout, registration).
    *   Secure endpoints that require authentication.
    *   Endpoints for managing "cases".
        *   `GET /api/cases` - List all cases.
        *   `GET /api/cases/:id` - Get a single case.
        *   `POST /api/cases` - Create a new case (should be triggered by Signoz alerts).
        *   `PUT /api/cases/:id` - Update a case (e.g., change status, add notes).
        *   `DELETE /api/cases/:id` - Delete a case.

2.  **Authentication**:
    *   User registration with hashed passwords.
    *   Login endpoint that returns a JWT.
    *   Middleware to protect routes that require authentication.

3.  **Database Schema**:
    *   `users` table (id, username, password_hash, created_at).
    *   `cases` table (id, title, description, status, created_at, updated_at).

4.  **Signoz Integration**:
    *   Create an SDK module (`signoz_sdk.rs`) to query a Signoz instance.
    *   The SDK should handle authentication with Signoz.
    *   It should provide functions to query for anomalous alerts and other relevant data for the dashboard.
    *   Implement a mechanism to automatically create a "case" when an anomalous alert is detected from Signoz. This could be a background worker or a webhook handler.

## Frontend Vue.js Application

### Core Technologies
- **Framework**: Vue.js (latest stable version).
- **State Management**: Pinia or Vuex.
- **Routing**: Vue Router.
- **HTTP Client**: Axios or Fetch API for connecting to the backend.

### Features
1.  **Authentication**:
    *   A login page with username and password fields.
    *   On successful login, store the authentication token (e.g., in `localStorage` or a cookie).
    *   Redirect to the dashboard after login.
    *   Implement route guards to protect dashboard and other authenticated routes.
    *   A logout button to clear the token and redirect to the login page.

2.  **Dashboard**:
    *   The main view after logging in.
    *   Fetch and display data from the backend's `/api/dashboard` endpoint (which in turn gets data from Signoz via the backend SDK).
    *   Display key metrics and visualizations from Signoz data.

3.  **Case Management**:
    *   A view to list all "cases" fetched from the backend (`/api/cases`).
    *   Allow users to view details of a single case.
    *   Provide an interface to update the status of a case or add notes.
    *   Cases are created automatically by the backend based on Signoz alerts, so no "Create Case" button is needed in the UI.
