#ifndef HOMA_WRAPPER_H
#define HOMA_WRAPPER_H

#ifdef __cplusplus
extern "C" {
#endif

#include <stdint.h>
#include <stddef.h>

// Forward declarations
typedef struct HomaTransport HomaTransport;
typedef struct HomaDriver HomaDriver;
typedef struct HomaOutMessage HomaOutMessage;
typedef struct HomaInMessage HomaInMessage;

// IP Address structure
typedef struct {
    uint32_t addr;
} HomaIpAddress;

// Socket Address structure
typedef struct {
    HomaIpAddress ip;
    uint16_t port;
} HomaSocketAddress;

// Message status enum
typedef enum {
    HOMA_STATUS_NOT_STARTED = 0,
    HOMA_STATUS_IN_PROGRESS = 1,
    HOMA_STATUS_CANCELED = 2,
    HOMA_STATUS_SENT = 3,
    HOMA_STATUS_COMPLETED = 4,
    HOMA_STATUS_FAILED = 5
} HomaMessageStatus;

// Function declarations
HomaDriver* homa_fake_driver_create(void);
void homa_driver_destroy(HomaDriver* driver);
HomaIpAddress homa_driver_get_local_address(HomaDriver* driver);
HomaTransport* homa_transport_create(HomaDriver* driver, uint64_t transport_id);
void homa_transport_destroy(HomaTransport* transport);
void homa_transport_poll(HomaTransport* transport);
HomaOutMessage* homa_transport_alloc(HomaTransport* transport, uint16_t source_port);
void homa_out_message_append(HomaOutMessage* message, const void* data, size_t length);
void homa_out_message_send(HomaOutMessage* message, HomaSocketAddress destination);
HomaMessageStatus homa_out_message_get_status(HomaOutMessage* message);
size_t homa_out_message_length(HomaOutMessage* message);
void homa_out_message_release(HomaOutMessage* message);
HomaInMessage* homa_transport_receive(HomaTransport* transport);
size_t homa_in_message_get(HomaInMessage* message, size_t offset, void* destination, size_t count);
size_t homa_in_message_length(HomaInMessage* message);
void homa_in_message_acknowledge(HomaInMessage* message);
int homa_in_message_dropped(HomaInMessage* message);
void homa_in_message_fail(HomaInMessage* message);
void homa_in_message_strip(HomaInMessage* message, size_t count);
void homa_in_message_release(HomaInMessage* message);
HomaIpAddress homa_ip_address_from_string(const char* addr_str);
const char* homa_ip_address_to_string(HomaIpAddress addr);

#ifdef __cplusplus
}
#endif

#endif // HOMA_WRAPPER_H
