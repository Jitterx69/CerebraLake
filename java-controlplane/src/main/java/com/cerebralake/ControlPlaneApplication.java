package com.cerebralake;

import com.cerebralake.service.StatePusher;
import org.springframework.boot.SpringApplication;
import org.springframework.boot.autoconfigure.SpringBootApplication;
import org.springframework.boot.web.context.WebServerInitializedEvent;
import org.springframework.context.ApplicationListener;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RestController;

import java.io.IOException;
import java.net.InetAddress;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.time.LocalDateTime;
import java.util.Optional;

@SpringBootApplication
public class ControlPlaneApplication implements ApplicationListener<WebServerInitializedEvent> {

    private final StatePusher statePusher;
    private int serverPort;

    public ControlPlaneApplication(StatePusher statePusher) {
        this.statePusher = statePusher;
    }

    public static void main(String[] args) {
        SpringApplication.run(ControlPlaneApplication.class, args);
    }

    /**
     * Called automatically when Tomcat finishes initialization.
     * This guarantees the port is known and ready to log & broadcast.
     */
    @Override
    public void onApplicationEvent(WebServerInitializedEvent event) {
        this.serverPort = event.getWebServer().getPort();
        System.out.println("Control Plane started on port: " + serverPort);

        // Write active port to file
        writeActivePortFile();

        // Detect Rust port if available
        Optional<String> rustPort = readRustPort();

        // Compose payload
        try {
            String host = InetAddress.getLocalHost().getHostAddress();
            String payload = String.format(
                    "{ \"rust_port\": \"%s\", \"java_port\": \"%d\", \"host\": \"%s\", \"timestamp\": \"%s\" }",
                    rustPort.orElse("unknown"), serverPort, host, LocalDateTime.now()
            );

            System.out.println("Refelcting control plane status to dashboard...");
            statePusher.pushState(payload);
        } catch (Exception e) {
            System.err.println("Failed to broadcast dashboard update: " + e.getMessage());
        }
    }

    private void writeActivePortFile() {
        try {
            Files.writeString(Paths.get("java_active_port.txt"), String.valueOf(serverPort));
            System.out.println("Logged Java Control Plane port to java_active_port.txt");
        } catch (IOException e) {
            System.err.println("Could not write java_active_port.txt: " + e.getMessage());
        }
    }

    private Optional<String> readRustPort() {
        try {
            Path path = Paths.get("../CerebraLake/active_port.txt");
            if (Files.exists(path)) {
                return Optional.of(Files.readString(path).trim());
            }
        } catch (IOException e) {
            System.err.println("Could not read Rust port: " + e.getMessage());
        }
        return Optional.empty();
    }
}

/**
 * REST controller for dashboard port auto-fetch.
 */
@RestController
class PortController {

    @GetMapping("/java_active_port")
    public String getJavaPort() throws IOException {
        Path path = Paths.get("java_active_port.txt");
        if (Files.exists(path)) {
            return Files.readString(path).trim();
        } else {
            return "unknown";
        }
    }

    @GetMapping("/")
    public String home() {
        return "☕ CerebraLake Control Plane is running.";
    }
}
