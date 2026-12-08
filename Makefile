.PHONY: dev build deploy test clean

# Local dev -- standard Axum server on port 3000
dev:
	cargo run

# Local dev with cargo-lambda (simulates Lambda runtime)
watch:
	cargo lambda watch

# Build for Lambda (ARM64 is ~20% cheaper on AWS)
build:
	cargo lambda build --release --arm64

# Deploy to AWS (needs cargo-lambda + AWS CLI configured)
deploy: build
	cargo lambda deploy rust-lambda-template \
		--iam-role $(LAMBDA_ROLE_ARN)

# Invoke locally with cargo-lambda
invoke:
	cargo lambda invoke --data-ascii '{"httpMethod":"GET","path":"/health"}'

test:
	cargo test

clean:
	cargo clean
