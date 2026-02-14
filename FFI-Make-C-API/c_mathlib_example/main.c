#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>

extern int add(int a, int b);

int main(void) {
  int sum = add(1, 2);
  printf("%d", sum);
}