# Base image
FROM ubuntu:24.04

# Set environment variables for non-interactive installs
ENV DEBIAN_FRONTEND=noninteractive

# Install dependencies
RUN apt update
RUN apt upgrade -y
RUN apt install -y \
    curl \
    unzip \
    zip \
    bash \
    gcc \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

ARG TESTER_HOME='/home/tester'    
RUN useradd -m -d $TESTER_HOME -s /bin/bash tester && \
    mkdir -p $TESTER_HOME && \
    chown -R tester:tester $TESTER_HOME

# Switch to the non-root user
USER tester

# Set the working directory to the user's home
WORKDIR $TESTER_HOME

# Install Nushell
RUN curl https://sh.rustup.rs -sSf | sh -s -- -y
ENV PATH="$TESTER_HOME/.cargo/bin:${PATH}"
RUN cargo install nu

# Install SDKMAN!
RUN curl -s "https://get.sdkman.io" | bash

# Load SDKMAN in every bash shell
RUN echo "source $TESTER_HOME/.sdkman/bin/sdkman-init.sh" >> ~/.bashrc

# Run SDKMAN! commands
RUN bash -c "source $TESTER_HOME/.sdkman/bin/sdkman-init.sh && sdk version"

# Set working directory
WORKDIR $TESTER_HOME

COPY --chown=tester dot_config/nushell/env.nu $TESTER_HOME/.config/nushell/env.nu
COPY --chown=tester dot_config/nushell/config.nu $TESTER_HOME/.config/nushell/config.nu
COPY --chown=tester dot_config/nushell/overlays/sdkman.nu $TESTER_HOME/.config/nushell/overlays/sdkman.nu

# RUN ["nu", "-v"]

# CMD ["nu" "--interactive"]
CMD ["bash"]
