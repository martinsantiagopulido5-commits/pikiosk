# Local AI data directory

ParlanteOS reserves the persistent `/data/ai` directory for optional offline AI components.
The directory is created on first boot and is not populated with a model, runtime, or network
download. This keeps the base Raspberry Pi 3 image small.

- `/data/ai/models`: user-provided model files.
- `/data/ai/config`: model and runtime configuration.
- `/data/ai/cache`: disposable inference/cache data.
- `/data/ai/data`: local knowledge bases and user data.

The directory is persistent across system updates and reboots. Model compatibility and memory
requirements depend on the runtime and model selected later.
