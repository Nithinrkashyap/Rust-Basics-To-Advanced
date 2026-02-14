#include "../opengl_wrapper_lib/opengl_wrapper_lib.h"
#include <stdio.h>
#include <stdlib.h>
#include <time.h>

// Simple collision detection
int check_collision(Sprite *a, Sprite *b) {
    return (a->x < b->x + b->width &&
            a->x + a->width > b->x &&
            a->y < b->y + b->height &&
            a->y + a->height > b->y);
}

int main() {
    // Create the game window
    create_game_window("Catch the Green Square! | Arrow Keys to Move | ESC to Quit", 800, 600);
    
    // Get the window reference
    GLFWwindow* window = get_window();
    if (!window) {
        fprintf(stderr, "Failed to get window reference!\n");
        return -1;
    }

    // Create player (red square)
    Sprite *player = create_sprite(100.0f, 150.0f, 30, 30, 255, 0, 0);
    
    // Create target (green square)
    Sprite *target = create_sprite(400.0f, 300.0f, 40, 40, 0, 255, 0);
    
    // Initialize random seed
    srand(time(NULL));
    
    // Game variables
    float moveSpeed = 5.0f;
    int score = 0;
    
    // Set up the projection matrix for 2D rendering
    glMatrixMode(GL_PROJECTION);
    glLoadIdentity();
    glOrtho(0, 800, 600, 0, -1, 1);
    glMatrixMode(GL_MODELVIEW);
    glLoadIdentity();

    // Enable 2D texturing and blending
    glEnable(GL_TEXTURE_2D);
    glEnable(GL_BLEND);
    glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);

    // Main game loop
    while (!window_should_close()) {
        // Clear the screen
        glClear(GL_COLOR_BUFFER_BIT);
        
        // Handle input
        if (glfwGetKey(window, GLFW_KEY_ESCAPE) == GLFW_PRESS) {
            break;
        }
        
        // Player movement
        if (glfwGetKey(window, GLFW_KEY_LEFT) == GLFW_PRESS) {
            player->x -= moveSpeed;
        }
        if (glfwGetKey(window, GLFW_KEY_RIGHT) == GLFW_PRESS) {
            player->x += moveSpeed;
        }
        if (glfwGetKey(window, GLFW_KEY_UP) == GLFW_PRESS) {
            player->y -= moveSpeed;
        }
        if (glfwGetKey(window, GLFW_KEY_DOWN) == GLFW_PRESS) {
            player->y += moveSpeed;
        }

        // Keep player within window bounds
        if (player->x < 0) player->x = 0;
        if (player->x > 800 - player->width) player->x = 800 - player->width;
        if (player->y < 0) player->y = 0;
        if (player->y > 600 - player->height) player->y = 600 - player->height;
        
        // Check for collision
        if (check_collision(player, target)) {
            // Move target to a new random position
            target->x = 50 + (rand() % 700);
            target->y = 50 + (rand() % 500);
            score++;
            printf("Score: %d\n", score);
        }

        // Render the sprites
        render_sprite(player);
        render_sprite(target);
        
        // Update the display
        update_game_window();
    }

    printf("Game Over! Final Score: %d\n", score);
    return 0;
}
