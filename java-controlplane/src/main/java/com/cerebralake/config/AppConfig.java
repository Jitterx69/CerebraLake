package com.cerebralake.config;

import org.springframework.context.annotation.Configuration;
import jakarta.annotation.PostConstruct;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Paths;

@Configuration
public class AppConfig {

    public static int rustPort = 3031; // default fallback

    @PostConstruct
    public void loadRustPort() {
        try {
            // Adjust path as needed depending on where your Rust app stores active_port.txt
            String portStr = Files.readString(Paths.get("../CerebraLake/active_port.txt")).trim();
            rustPort = Integer.parseInt(portStr);
            System.out.println("Detected active Rust port: " + rustPort);
        } catch (IOException e) {
            System.out.println("Could not read Rust port file. Defaulting to 3031.");
        }
    }
}
