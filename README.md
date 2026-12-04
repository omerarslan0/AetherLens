# AetherLens 👁️

![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Build Status](https://img.shields.io/github/actions/workflow/status/omerarslan0/AetherLens/ci.yml?branch=main)
![Rust](https://img.shields.io/badge/Core-Rust_1.80-orange.svg?logo=rust)
![.NET](https://img.shields.io/badge/Backend-.NET_8.0-purple.svg?logo=dotnet)
![Next.js](https://img.shields.io/badge/Frontend-Next.js_15-black.svg?logo=next.js)

**AetherLens** is a next-generation network traffic analysis platform designed for real-time visualization and security anomaly detection. By leveraging a high-performance **Rust** core engine, a scalable **.NET 8** backend, and a reactive **Next.js** dashboard, AetherLens bridges the gap between low-level packet capture and high-level security insights.

> **Note:** This project is designed for Windows environments utilizing the Npcap driver for raw packet capture.

## 🚀 Key Features

- **⚡ Native Packet Capture:** Rust engine built on `pnet` (Npcap on Windows, libpcap on Linux), with per-process attribution of each connection.
- **🛡️ Real-Time Suspicious-Connection Alerts:** Flags outbound Telnet (23), SMB (445), RDP (3389) and IRC (6667) connections, each with a reason and a confidence score.
- **📊 Interactive War Room:**
  - 60 FPS real-time charts powered by SignalR and MessagePack.
  - Live process-level bandwidth tracking.
  - "Red Team" simulation mode for testing detection rules without live malware.
- **🔌 Modern Architecture:** gRPC streaming, WebSocket broadcasting, and a microservices-ready design.

## 📸 Screenshots

![Dashboard](assets/screenshots/dashboard.jpeg)
> The "War Room" dashboard showing real-time throughput and detected anomalies.

## 🛠️ Architecture

AetherLens follows a strict separation of concerns:

1.  **Core Engine (`aether_core`)**: Rust service running as a privileged process to capture packets.
2.  **Backend API (`AetherLens.Api`)**: .NET 8 service that aggregates streams and manages client state.
3.  **Dashboard (`web-dashboard`)**: Next.js 15 application for visualization.

For a deep dive into the system design, see [ARCHITECTURE.md](ARCHITECTURE.md).

## 🏁 Quick Start

### Prerequisites
- **Windows 10/11**
- **[Npcap](https://nmap.org/npcap/)** (Install with "WinPcap API-compatible Mode" checked)
- **Rust Toolchain** (`rustup`)
- **.NET 8 SDK**
- **Node.js 20+**

### Run with Docker (demo mode)

```bash
docker compose up --build
```

Then open http://localhost:3000.

### Installation

1.  **Clone the repository:**
    ```bash
    git clone https://github.com/omerarslan0/AetherLens.git
    cd AetherLens
    ```

2.  **Setup Npcap SDK:**
    *   Download the **Npcap SDK** from [nmap.org](https://nmap.org/npcap/).
    *   Extract the ZIP.
    *   Copy the `Lib` folder from the SDK to `AetherLens/npcap-sdk/Lib`.
    *   *Why?* The Rust `pnet` crate needs these libraries to link against the NDIS driver.

3.  **Run the Lab:**
    Run the launcher script as **Administrator**:
    ```cmd
    start_lab.bat
    ```

4.  **Select Mode:**
    - **[1] Live Capture:** Captures real traffic from your Wi-Fi/Ethernet.
    - **[2] Demo Mode:** Simulates a cyber-attack scenario (perfect for testing UI).

## 🧪 Testing

CI runs both suites on every push and pull request.

### Core Engine (Rust)
```bash
cd core-engine
cargo test
```

### Backend API (.NET)
```bash
cd AetherLens.Tests
dotnet test
```

## 🗺️ Roadmap

- [x] Real-time Packet Capture (Windows/Npcap)
- [x] Suspicious outbound connection alerts (Telnet, SMB, RDP, IRC)
- [x] Live Dashboard with SignalR
- [ ] **Linux Support** (eBPF / AF_PACKET)
- [ ] **PCAP Replay** (Analyze historical capture files)
- [x] Docker Compose (demo mode)
- [ ] **Port Scan Detection** (SYN and connect scans)
- [ ] **Protocol/Port Mismatch Detection**
- [ ] **Plugin System** (WASM-based detection rules)

## 🤝 Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) for details on our code of conduct and the process for submitting pull requests.

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
