# Signoz SIEM

## Development Environment

This guide will walk you through setting up a local development environment using `kind` (Kubernetes IN Docker) and `skaffold`.

### Prerequisites

*   [Docker](https://docs.docker.com/get-docker/)
*   [kubectl](https://kubernetes.io/docs/tasks/tools/install-kubectl/)
*   [kind](https://kind.sigs.k8s.io/docs/user/quick-start/#installation)
*   [skaffold](https://skaffold.dev/docs/install/)

### Setup

1.  **Create a local Kubernetes cluster with `kind`:**

    ```sh
    kind create cluster
    ```

2.  **Deploy the application using `skaffold`:**

    This command will build the Docker images, deploy the Kubernetes manifests, and start the development environment with live reloading.

    ```sh
    skaffold dev
    ```

Your development environment is now running. Skaffold will automatically sync file changes and redeploy services as needed.
