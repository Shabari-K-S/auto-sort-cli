
# 📂 AutoSort

**AutoSort** is a high-performance, background daemon written in Rust that automatically organizes your chaotic `~/Downloads` folder. It watches for new files and instantly sorts them into categories (Images, Docs, Installers, etc.) based on your custom rules.

## 🚀 Features

-   **⚡ Real-time Watcher**: Uses filesystem events (`notify`) to move files the moment they are saved.
-   **🛡️ Download Safe**: Implements **debouncing** to ensure files aren't moved while they are still downloading (wait for write locks to release).
-   **🔧 Fully Configurable**: Define your own folder rules and extensions in `config.toml`.
-   **🗑️ Junk Filtering**: Automatically ignores partial downloads (`.crdownload`, `.tmp`).
-   **🔄 Collision Handling**: Never overwrites files. If `image.jpg` exists, it renames the new one to `image_170322.jpg`.
-   **📂 Fallback Handling**: Unmatched files are safely moved to an `Others/` folder so your root directory stays clean.

## 📦 Installation

### Prerequisites
You need **Rust** and **Cargo** installed.
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Build from Source
```bash
# Clone the repository
git clone https://github.com/Shabari-K-S/auto-sort-cli.git
cd auto-sort-cli

# Build the release binary
cargo build --release

# (Optional) Move binary to your path
sudo cp target/release/auto_sort /usr/local/bin/
```

## 🛠️ Configuration

Create a `config.toml` file in the same directory as the binary (or in your home folder).

```toml
# config.toml

# Files to ignore (e.g., partial downloads)
ignored_extensions = ["crdownload", "part", "tmp", "download"]

# Where to put files that don't match any rule.
fallback_folder = "Others"

[rules]
"Images" = ["jpg", "png", "gif", "webp", "svg"]
"Documents" = ["pdf", "docx", "txt", "md", "csv"]
"Installers" = ["exe", "msi", "deb", "rpm", "iso"]
"Code" = ["rs", "py", "cpp", "js", "html", "css"]
"Torrents" = ["torrent"]
```

## 💻 Usage

### 1. One-Shot Organization
Clean up your existing mess instantly.
```bash
auto-sort organize
```

### 2. Daemon Mode (Watch)
Keep running in the background to sort new files as they arrive.
```bash
auto-sort watch
```

## 🐧 Run as a Service (Linux Systemd)

To make AutoSort run automatically on startup (recommended for Arch Linux/Ubuntu):

1.  Create the service file:
    ```bash
    mkdir -p ~/.config/systemd/user/
    nano ~/.config/systemd/user/autosort.service
    ```

2.  Paste the following config (update paths):
    ```ini
    [Unit]
    Description=AutoSort Downloads Organizer
    After=network.target

    [Service]
    # REPLACE /path/to/ WITH YOUR ACTUAL PATH
    ExecStart=/path/to/auto_sort/target/release/auto_sort watch
    WorkingDirectory=/path/to/auto_sort/
    Restart=always
    RestartSec=10

    [Install]
    WantedBy=default.target
    ```

3.  Enable and start:
    ```bash
    systemctl --user enable --now autosort
    ```

4.  Check status:
    ```bash
    systemctl --user status autosort
    ```

## 🤝 Contributing

Pull requests are welcome! For major changes, please open an issue first to discuss what you would like to change.
