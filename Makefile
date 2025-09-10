# 工程名称（可修改）
APP_NAME := com2tcp

# 编译模式
MODE ?= release

# cargo 编译目录
BUILD_DIR := target

# Rust 默认 profile 选项
CARGO_FLAGS := --release

# 目标平台
TARGET_WIN := x86_64-pc-windows-gnu
TARGET_ARM := aarch64-unknown-linux-gnu

# 输出目录
OUT_DIR := build

# 默认目标
all: linux-arm windows

# ==============================
# Windows 可执行文件 (MinGW)
# ==============================
windows:
	@echo "Building for Windows (64-bit, MinGW)..."
	rustup target add $(TARGET_WIN)
	cargo build --target $(TARGET_WIN) $(CARGO_FLAGS)
	mkdir -p $(OUT_DIR)
	cp $(BUILD_DIR)/$(TARGET_WIN)/$(MODE)/$(APP_NAME).exe $(OUT_DIR)/$(APP_NAME)-windows.exe

# ==============================
# ARM64 Linux 可执行文件
# ==============================
linux-arm:
	@echo "Building for ARM64 Linux..."
	rustup target add $(TARGET_ARM)
	cargo build --target $(TARGET_ARM) $(CARGO_FLAGS)
	mkdir -p $(OUT_DIR)
	cp $(BUILD_DIR)/$(TARGET_ARM)/$(MODE)/$(APP_NAME) $(OUT_DIR)/$(APP_NAME)-aarch64-linux

# ==============================
# windows交叉编译到 ARM64
# ==============================
cross-build:
	@echo "cross building for ARM64 Linux..."		
	cross build --target aarch64-unknown-linux-gnu $(CARGO_FLAGS)

# 运行客户端 TCP->Serial
run-client:
	@echo "run client..."
	cargo run --bin client -- --cfg config/client/config.toml

# 运行服务端 Serial->TCP
run-server:
	@echo "run server..."
	cargo run --bin server -- --cfg config/server/config.toml

# ==============================
# 清理
# ==============================
clean:
	cargo clean
	rm -rf $(OUT_DIR)

.PHONY: all windows linux-arm clean cross-build run-client run-server
