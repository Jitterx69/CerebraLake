package com.cerebralake.controlplane.controller;

import org.springframework.web.bind.annotation.*;
import org.springframework.http.*;
import org.springframework.web.client.RestTemplate;
import java.util.*;

@RestController
@RequestMapping("/api")
public class ApiController {

    private final RestTemplate restTemplate = new RestTemplate();

    private String rustPort() {
        try {
            return java.nio.file.Files.readString(java.nio.file.Path.of("../CerebraLake/active_port.txt")).trim();
        } catch (Exception e) {
            return "3031"; // fallback
        }
    }

    @GetMapping("/state")
    public Map<String, Object> getState() {
        String rustPort = rustPort();
        String rustHealthUrl = "http://127.0.0.1:" + rustPort + "/health";
        String rustMetricsUrl = "http://127.0.0.1:" + rustPort + "/metrics";
        String rustStateUrl = "http://127.0.0.1:" + rustPort + "/state";

        Map<String, Object> map = new HashMap<>();
        map.put("controlPlanePort", System.getProperty("server.port", "60698"));
        map.put("rustPort", rustPort);

        try {
            ResponseEntity<String> health = restTemplate.getForEntity(rustHealthUrl, String.class);
            map.put("rustHealth", health.getBody());
        } catch (Exception e) {
            map.put("rustHealth", "DOWN");
        }

        try {
            ResponseEntity<String> metrics = restTemplate.getForEntity(rustMetricsUrl, String.class);
            map.put("metrics", metrics.getBody());
        } catch (Exception e) {
            map.put("metrics", "N/A");
        }

        try {
            ResponseEntity<String> state = restTemplate.getForEntity(rustStateUrl, String.class);
            map.put("rustState", state.getBody());
        } catch (Exception e) {
            map.put("rustState", "N/A");
        }

        map.put("timestamp", System.currentTimeMillis());
        return map;
    }

    // Proxy management commands (React → Java → Rust)
    @PostMapping("/optimize")
    public ResponseEntity<String> optimize() {
        return proxyToRust("/optimize");
    }

    @PostMapping("/flush")
    public ResponseEntity<String> flush() {
        return proxyToRust("/flush");
    }

    @PostMapping("/reload")
    public ResponseEntity<String> reload() {
        return proxyToRust("/reload");
    }

    private ResponseEntity<String> proxyToRust(String path) {
        String rustPort = rustPort();
        String url = "http://127.0.0.1:" + rustPort + path;
        try {
            restTemplate.postForEntity(url, null, String.class);
            return ResponseEntity.ok("Triggered " + path);
        } catch (Exception e) {
            return ResponseEntity.status(HttpStatus.BAD_GATEWAY).body("Rust unreachable");
        }
    }
}
