// Си-интерфейс библиотеки умной розетки (libsmart_socket.a / libsmart_socket.dylib)
#pragma once
#include <stdbool.h>

typedef struct SmartSocket SmartSocket;

SmartSocket *smart_socket_new(bool on, float power);
void smart_socket_free(SmartSocket *socket);

void smart_socket_turn_on(SmartSocket *socket);
void smart_socket_turn_off(SmartSocket *socket);

bool smart_socket_is_on(const SmartSocket *socket);
float smart_socket_power(const SmartSocket *socket);
