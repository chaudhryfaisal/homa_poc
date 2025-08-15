#include "HomaModule/homa.h"
#include <sys/socket.h>
#include <netinet/in.h>
#include <sys/mman.h>
#include <unistd.h>
#include <errno.h>

// Additional constants and helper definitions for Rust bindings
#define HOMA_SOCKET_FAMILY AF_INET
#define HOMA_SOCKET_TYPE SOCK_DGRAM
#define HOMA_PROTOCOL IPPROTO_HOMA

// Helper function declarations that we'll implement in Rust
// These are just for bindgen to see the signatures