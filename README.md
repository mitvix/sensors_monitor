# Monitor Sensors
Um monitor em tempo real de sensores de temperatura e ventoinhas do sistema, construído com Rust usando o framework EGUI (eframe).

<img width="421" height="690" alt="image" src="https://github.com/user-attachments/assets/87484465-b8a8-44a9-944e-4130f7ed0c6d" />


## ✨ Features

- ✅ **Monitoramento em tempo real** – atualiza os dados a cada segundo.
- 🌡️ **Temperaturas** – lista todos os sensores de temperatura com valores e barras de progresso coloridas.
- 💨 **Ventoinhas do sistema** – mostra RPM das ventoinhas com escala normalizada (até 3000 RPM).
- 🎨 **Código por alerta**:
  - 🔵 Azul: < 65°C
  - 🟠 Laranja: 65–79,9°C
  - 🔴 Vermelho: ≥ 80°C
- 🖥️ **Interface leve** – guiada pela biblioteca EGUI (eframe), sem dependências pesadas.

---

## 📦 Requisitos

| Dependência | Versão mínima |
|-------------|--------------|
| Rust        | 1.75+         |
| `eframe`    | 0.20+         |
| `serde_json`| 1.0+          |
| `lm_sensors`| instalado no sistema Linux |

---

## 🚀 Como Instalar

### 1. Instale as dependências do sistema (Linux)

```bash
sudo apt update && sudo apt install build-essential libegl-dev libx11-dev pkg-config
sudo apt install lm-sensors  # para o comando `sensors`
```

### 2. Clone o repositório

```bash
git clone https://github.com/mitvix/sensors_monitor.git
cd repo
cargo new sensors_monitor --init --name sensors_monitor
# Copie os arquivos Rust acima no novo projeto e atualize Cargo.toml conforme abaixo.
```

### 3. Adicione as dependências em `Cargo.toml`

```toml
[package]
name = "sensors_monitor"
version = "0.1"
edition = "2026"

[dependencies]
eframe = "0.29"
serde_json = "1.0"
```

### 4. Compile e execute

```bash
cargo run --release
# ou, para compilar primeiro:
cargo build --release
./target/release/sensors_monitor
```

---

## 📁 Estrutura do Projeto

```
sensors-monitor/
├── Cargo.toml
├── README.md
└── src/
    └── main.rs          # código principal
```

---

## 🔍 Como Funciona

1. O aplicativo executa o comando `sensors -j` a cada segundo em um thread separada.
2. A saída JSON é parseada e os valores de `temp_*_input` e `fan_*_input` são extraídos.
3. Um thread background atualiza o estado com as novas leituras.
4. O loop EGUI renderiza duas seções: ventoinhas (RPM) e temperaturas (°C), cada uma com bars normalizadas.

---

## 🎛️ Configuração

- **Janela:** 520 × 480 px (ajustável via `eframe::NativeOptions`).
- **Atualização:** a cada 1 segundo (`Duration::from_secs(1)`).
- **Escala de ventoinha:** normalizada até 3000 RPM.

---


## 📜 Licença

Este projeto é distribuído sob a **Licença Pública Geral GNU v3 (GPL-3)**.

---


## 📜 Garantias

Nenhuma ;-)
Be happy! 

---
---

*Feito com Rust e um toque do Exterminador(AI).*
