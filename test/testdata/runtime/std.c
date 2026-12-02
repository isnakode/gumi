
#include <stdio.h>
#include <string.h>

void aru_write(const char *msg, int len) {
  fwrite(msg, 1, len, stdout);
}

void aru_memory_read(const char *src, char *dest, int len) {
  memcpy(dest, src, len);
}