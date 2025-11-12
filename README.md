# 🧠 CerebraLake

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=flat&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Java](https://img.shields.io/badge/java-%23ED8B00.svg?style=flat&logo=openjdk&logoColor=white)](https://www.java.com/)
[![React](https://img.shields.io/badge/react-%2320232a.svg?style=flat&logo=react&logoColor=%2361DAFB)](https://reactjs.org/)

> A groundbreaking **multi-language control-plane and data orchestration system** that unifies Rust's performance, Java's reliability, and React's interactivity into one cohesive architecture.

---

## 📋 Table of Contents

- [Overview](#-overview)
- [Architecture](#-architecture)
- [Key Features](#-key-features)
- [Tech Stack](#-tech-stack)
- [Getting Started](#-getting-started)
  - [Prerequisites](#prerequisites)
  - [Installation](#installation)
  - [Running the Services](#running-the-services)
- [Project Structure](#-project-structure)
- [Usage](#-usage)
- [Deployment](#-deployment)
- [Roadmap](#-roadmap)
- [Contributing](#-contributing)
- [License](#-license)
- [Contact](#-contact)

---

## 🌍 Overview

**CerebraLake** is a modular, real-time monitoring and control system designed for high-performance distributed environments. By integrating three powerful technologies, it delivers a seamless experience for data ingestion, orchestration, and visualization.

### Why CerebraLake?

- **🦀 Rust Core**: Lightning-fast data processing and low-level system control
- **☕ Java Control Plane**: Enterprise-grade orchestration and coordination
- **⚛️ React Dashboard**: Beautiful, real-time system monitoring

Each layer operates independently while maintaining seamless integration through REST APIs and file-based discovery.

---

## 🏛️ Architecture

```
┌──────────────────────────────────────────────────────────────┐
│                     React Dashboard                           │
│              (Real-time Monitoring Interface)                 │
└────────────────────────┬─────────────────────────────────────┘
                         │ REST API / WebSocket
                         ▼
┌──────────────────────────────────────────────────────────────┐
│              Java Control Plane (Spring Boot)                 │
│  • Orchestration Logic        • State Management             │
│  • Service Discovery          • Health Monitoring            │
└────────────────────────┬─────────────────────────────────────┘
                         │ HTTP / File I/O
                         ▼
┌──────────────────────────────────────────────────────────────┐
│                   Rust Core (Axum Server)                     │
│  • High-throughput Data Ingestion  • Metrics Collection      │
│  • Dynamic Port Allocation         • Health Endpoints        │
└──────────────────────────────────────────────────────────────┘
```

### Communication Flow

| Layer | Technology | Primary Responsibility |
|-------|------------|------------------------|
| 🦀 **Data Plane** | Rust (Axum, Tokio) | Low-level data ingestion, processing, and real-time metric emission |
| ☕ **Control Plane** | Spring Boot | Service coordination, orchestration, and state management |
| ⚛️ **Presentation** | React + Vite | Real-time visualization and system monitoring |

---

## ✨ Key Features

### 🔄 **Auto-Discovery System**
- Dynamic port allocation with automatic service discovery
- Zero-configuration inter-service communication
- File-based port registry (`active_port.txt`, `java_active_port.txt`)

### ⚡ **Real-Time Monitoring**
- Live metrics dashboard with auto-refresh
- Health status indicators for all services
- Connection visualization and uptime tracking

### 🔗 **Cross-Language Integration**
- Seamless Rust ↔ Java communication via REST
- React consumes metrics from both backend services
- Standard HTTP/REST patterns for universal compatibility

### 🚀 **Stateless Architecture**
- Each component runs independently
- Automatic reconnection and service recovery
- No complex configuration required

### 📊 **Clean Observability**
- Structured logging across all layers
- Prometheus-compatible metrics endpoints
- Centralized health monitoring

---

## 🛠️ Tech Stack

| Component | Technologies | Purpose |
|-----------|-------------|---------|
| **Backend - Rust** | Axum, Tokio, Serde, Hyper | High-performance async data plane |
| **Backend - Java** | Spring Boot, WebFlux, Maven | Reactive orchestration layer |
| **Frontend** | React 18, TypeScript, Vite, TailwindCSS | Modern, responsive UI |
| **Integration** | REST APIs, File I/O | Cross-language communication |

---

## 🚀 Getting Started

### Prerequisites

Ensure you have the following installed:

- **Rust** (1.70+) → [Install Rust](https://www.rust-lang.org/tools/install)
- **Java JDK** (17+) → [Adoptium JDK](https://adoptium.net)
- **Maven** (3.8+) → [Install Maven](https://maven.apache.org/install.html)
- **Node.js** (18+) → [Download Node.js](https://nodejs.org)

### Installation

Clone the repository:

```bash
git clone https://github.com/Jitterx69/CerebraLake.git
cd CerebraLake
```

### Running the Services

#### Option 1: Manual Startup

**1. Start the Rust Core**

```bash
cd rust-core
cargo run
```

The Rust service will:
- Automatically select a free port
- Write the port to `active_port.txt`
- Expose endpoints at `/metrics` and `/health`

**2. Start the Java Control Plane**

```bash
cd java-controlplane
mvn spring-boot:run
```

The Java service will:
- Read Rust's port from `active_port.txt`
- Write its own port to `java_active_port.txt`
- Start the orchestration layer

**3. Launch the React Dashboard**

```bash
cd react-dashboard
npm install
npm run dev
```

Open your browser at **http://localhost:3000** to view the dashboard.

#### Option 2: One-Command Startup (Recommended)

Use the provided startup script:

```bash
chmod +x run_all.sh
./run_all.sh
```

This will start all three services in the correct order.

---

## 📁 Project Structure

```
CerebraLake/
├── rust-core/                 # 🦀 Rust data plane
│   ├── src/
│   │   └── main.rs
│   ├── Cargo.toml
│   └── active_port.txt       # Auto-generated port file
│
├── java-controlplane/         # ☕ Spring Boot orchestration
│   ├── src/
│   │   └── main/
│   ├── pom.xml
│   └── java_active_port.txt  # Auto-generated port file
│
├── react-dashboard/           # ⚛️ React monitoring UI
│   ├── src/
│   │   ├── components/
│   │   ├── App.tsx
│   │   └── main.tsx
│   ├── package.json
│   └── vite.config.ts
│
├── docker-compose.yml         # Container orchestration
├── run_all.sh                 # Startup script
├── .gitignore
├── LICENSE
└── README.md
```

---

## 💻 Usage

### Accessing the Dashboard

Once all services are running, navigate to:

```
http://localhost:3000
```

The dashboard displays:
- ✅ Service health status
- 🔌 Active ports for Rust and Java services
- 📊 Real-time system metrics
- 🕒 Last update timestamp

### API Endpoints

**Rust Core** (Dynamic Port - check `active_port.txt`)
```
GET /health          # Health check
GET /metrics         # Prometheus metrics
GET /active_port     # Current port info
```

**Java Control Plane** (Dynamic Port - check `java_active_port.txt`)
```
GET /api/health      # Health check
GET /api/state       # Current system state
POST /api/control    # Control operations
```

---

## 🐳 Deployment

### Docker Compose

Deploy the entire stack with Docker:

```yaml
version: '3.8'
services:
  rust-core:
    build: ./rust-core
    ports:
      - "8000:8000"
    networks:
      - cerebralake-net

  java-controlplane:
    build: ./java-controlplane
    ports:
      - "8080:8080"
    depends_on:
      - rust-core
    networks:
      - cerebralake-net

  react-dashboard:
    build: ./react-dashboard
    ports:
      - "3000:3000"
    depends_on:
      - java-controlplane
    networks:
      - cerebralake-net

networks:
  cerebralake-net:
    driver: bridge
```

Run with:

```bash
docker-compose up --build
```

---

## 🗺️ Roadmap

### ✅ Current Features
- [x] Dynamic port allocation and discovery
- [x] Real-time health monitoring
- [x] Cross-language REST communication
- [x] React-based visualization dashboard

### 🚧 Upcoming Features
- [ ] WebSocket support for real-time updates
- [ ] PostgreSQL integration for persistent storage
- [ ] Kafka-based message queue for telemetry
- [ ] Prometheus metrics exporter
- [ ] Grafana dashboard templates
- [ ] Kubernetes deployment manifests
- [ ] Authentication and authorization layer
- [ ] Circuit breaker patterns
- [ ] Distributed tracing with OpenTelemetry

---

## 🤝 Contributing

Contributions are welcome! Please follow these steps:

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

### Development Guidelines

- Follow the existing code style in each language
- Add tests for new features
- Update documentation as needed
- Ensure all services start successfully before submitting

---

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---

## 📧 Contact

**Mohit** (Jitterx69)

- GitHub: [@Jitterx69](https://github.com/Jitterx69)
- Email: developer@cerebralake.dev
- Project Link: [https://github.com/Jitterx69/CerebraLake](https://github.com/Jitterx69/CerebraLake)

---

<div align="center">

**Built with 🧠 by passionate engineers & JitterX**

*A cross-language symphony of Rust 🦀 + Java ☕ + React ⚛️*

⭐ **Star this repo if you find it useful!** ⭐

</div>
