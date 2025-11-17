# Signoz SIEM

This project is a SIEM (Security Information and Event Management) application built on top of [Signoz](https://signoz.io/). It provides tooling for security monitoring, threat detection, and incident response.

## 🚀 Getting Started

This guide will walk you through setting up a local development environment using `kind` (Kubernetes IN Docker) and `skaffold`.

### Prerequisites

*   [Docker](https://docs.docker.com/get-docker/)
*   [kubectl](https://kubernetes.io/docs/tasks/tools/install-kubectl/)
*   [kind](https://kind.sigs.k8s.io/docs/user/quick-start/#installation)
*   [skaffold](https://skaffold.dev/docs/install/)

### Local Development Setup

1.  **Create a local Kubernetes cluster with `kind`:**
    ```sh
    kind create cluster
    ```

2.  **Deploy the application using `skaffold`:**
    This command builds the Docker images, deploys the Kubernetes manifests, and starts the development environment with live reloading.
    ```sh
    skaffold dev
    ```

## 🗺️ Roadmap & Future Work

Here are some of the key features and improvements planned for the future:

### Asset Management
- [ ] Create a concept of assets.
- [ ] Associate alerts with a specific asset instead of just hostnames.
- [ ] Build a UI for managing assets.

### Data Parsing & Normalization
- [ ] Refactor Tetragon OTel data parsing to selectively extract fields and add `process.name`.
- [ ] Adopt a standard schema (e.g., [OCSF](https://schema.ocsf.io/1.7.0/classes/process_activity) or [ECS](https://www.elastic.co/docs/reference/ecs/ecs-process)) for event types.
- [ ] Map fields automatically for custom Linux/Tetragon products (process creation, network connection, file events).

### Rule Engine Enhancements
- [ ] Support Sigma rules directly for both detection (against Signoz) and correlation (against PostgreSQL alerts).
- [ ] Move away from the custom rule type in favor of the Sigma standard.

### Incident Response & Case Management
- [ ] Add a "cases" feature to group related alerts into a single incident.
- [ ] Allow analysts to link multiple alerts to a case.
- [ ] Add case metadata (status, owner, severity).
- [ ] Expand the dashboard for a heads-up display of open case statuses.

### Notifications
- [ ] Add notification support for new alerts (e.g., using Apprise).

### Advanced Features
- [ ] Implement an OTel-Arrow receiver for real-time queries against OTel streams.
- [ ] Support Yara through OSQuery.

## 📚 References

*   [File Monitoring with eBPF and Tetragon, Part 1](https://isovalent.com/blog/post/file-monitoring-with-ebpf-and-tetragon-part-1/)
