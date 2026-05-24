build:
  cd 'integration-testing' && cargo build

build-image:
  docker build . -t sdkman-nushell-it

build-image-debug:
  docker build . -t sdkman-nushell-it --debug --progress plain

run:
  docker run -it sdkman-nushell-it:latest

test:
  cd 'integration-testing' && cargo test --test sdkman-steps

all: build-image build test