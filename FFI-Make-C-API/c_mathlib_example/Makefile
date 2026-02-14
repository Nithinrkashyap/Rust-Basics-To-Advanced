# Compiler and flags
CC = gcc
CFLAGS = -Wall
LDFLAGS = -L../mathlib/target/release -lmathlib -Wl,-rpath,../mathlib/target/release
TARGET = c_mathlib_example

# Default target
all: $(TARGET)

# Build target
$(TARGET): main.c
	$(CC) $(CFLAGS) -o $@ $^ $(LDFLAGS)

# Run the program with DYLD_LIBRARY_PATH set for macOS
run: $(TARGET)
	DYLD_LIBRARY_PATH=../mathlib/target/release ./$(TARGET)

# Clean build artifacts
clean:
	rm -f $(TARGET)

.PHONY: all run clean