OUTPUT_DIR = ./c_output

OPENGL_WRAPPER_LIB_DIR = ./opengl_wrapper_lib
OPENGL_WRAPPER_LIB_SRC = $(OPENGL_WRAPPER_LIB_DIR)/opengl_wrapper_lib.c
OPENGL_WRAPPER_LIB_OBJ = $(OUTPUT_DIR)/opengl_wrapper_lib.o
OPENGL_WRAPPER_LIB = openglwrapper
OPENGL_WRAPPER_LIB_SO = $(OUTPUT_DIR)/lib$(OPENGL_WRAPPER_LIB).so

TEST_GAME_DIR = ./c_test_game
TEST_GAME_SRC = $(TEST_GAME_DIR)/test_game.c
TEST_GAME_EXE = $(OUTPUT_DIR)/test_game_exe

# GLFW paths for macOS
GLFW_INC = /usr/local/include
GLFW_LIB = /usr/local/lib

# Architecture and compiler flags
ARCH_FLAGS = -arch arm64
CFLAGS = -fPIC -I$(GLFW_INC) -DGL_SILENCE_DEPRECATION -std=c99
LDFLAGS = -L$(GLFW_LIB) -lglfw3 -framework OpenGL -framework Cocoa -framework IOKit -framework CoreVideo

.PHONY: build-c
build-c:
	@echo "Building OpenGL Wrapper library..."
	mkdir -p $(OUTPUT_DIR)
	gcc $(ARCH_FLAGS) -c $(CFLAGS) $(OPENGL_WRAPPER_LIB_SRC) -o $(OPENGL_WRAPPER_LIB_OBJ)
	ar rcs $(OUTPUT_DIR)/lib$(OPENGL_WRAPPER_LIB).a $(OPENGL_WRAPPER_LIB_OBJ)

.PHONY: run-c
run-c: build-c
	@echo "Running Test Game..."
	gcc $(ARCH_FLAGS) $(TEST_GAME_SRC) -o $(TEST_GAME_EXE) -I$(GLFW_INC) -L$(OUTPUT_DIR) -l$(OPENGL_WRAPPER_LIB) -L/usr/local/lib -lglfw3 -framework OpenGL -framework Cocoa -framework IOKit -framework CoreVideo
	$(TEST_GAME_EXE)

.PHONY: clean
clean:
	@echo "Cleaning build artifacts..."
	rm -rf $(OUTPUT_DIR)/*

.PHONY: test-rust
test-rust:
	@echo "Running Rust Tests Serially..."
	cargo test --manifest-path ./my_game_engine/Cargo.toml tests::test_simple_game_loop -- --nocapture --ignored
	cargo test --manifest-path ./my_game_engine/Cargo.toml tests::test_sprite_rendering -- --nocapture --ignored
	cargo test --manifest-path ./my_game_engine/Cargo.toml tests::test_screen_clearing -- --nocapture --ignored
	cargo test --manifest-path ./my_game_engine/Cargo.toml tests::test_key_presses -- --nocapture --ignored
	cargo test --manifest-path ./my_game_engine/Cargo.toml tests::test_sprite_position_update -- --nocapture --ignored
