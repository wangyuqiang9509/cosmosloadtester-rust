.PHONY: all build build-server build-ui run test clean proto help

# 默认目标
all: build

# 构建所有组件
build: build-ui build-server

# 构建 Rust 服务器
build-server:
	@echo "构建 Rust 服务器..."
	cargo build --release

# 构建 UI
build-ui:
	@echo "构建 React UI..."
	cd ui && npm install && npm run build

# 生成 Protocol Buffers 代码
proto:
	@echo "生成 Protocol Buffers 代码..."
	cd proto && buf generate --template buf.gen.yaml
	cd proto && buf generate --template buf.gen.ts.grpcweb.yaml --include-imports

# 运行服务器（开发模式）
run:
	@echo "运行服务器..."
	cargo run --bin loadtest-server -- --port 8080

# 运行服务器（生产模式）
run-release:
	@echo "运行服务器（生产模式）..."
	./target/release/loadtest-server --port 8080

# 运行测试
test:
	@echo "运行测试..."
	cargo test

# 清理构建文件
clean:
	@echo "清理构建文件..."
	cargo clean
	rm -rf ui/build
	rm -rf ui/node_modules

# 检查代码
check:
	@echo "检查代码..."
	cargo check
	cargo clippy -- -D warnings

# 格式化代码
fmt:
	@echo "格式化代码..."
	cargo fmt

# 显示帮助信息
help:
	@echo "可用的 make 目标:"
	@echo "  all          - 构建所有组件（默认）"
	@echo "  build        - 构建服务器和 UI"
	@echo "  build-server - 仅构建 Rust 服务器"
	@echo "  build-ui     - 仅构建 React UI"
	@echo "  proto        - 生成 Protocol Buffers 代码"
	@echo "  run          - 运行服务器（开发模式）"
	@echo "  run-release  - 运行服务器（生产模式）"
	@echo "  test         - 运行测试"
	@echo "  check        - 检查代码"
	@echo "  fmt          - 格式化代码"
	@echo "  clean        - 清理构建文件"
	@echo "  help         - 显示此帮助信息"

