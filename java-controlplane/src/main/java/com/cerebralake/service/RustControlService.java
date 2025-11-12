package com.cerebralake.service;

import com.cerebralake.config.AppConfig;
import org.springframework.http.ResponseEntity;
import org.springframework.stereotype.Service;
import org.springframework.web.client.RestTemplate;
import org.springframework.web.client.HttpServerErrorException;
import org.springframework.web.client.ResourceAccessException;
import java.time.Duration;
import org.springframework.http.client.SimpleClientHttpRequestFactory;

@Service
public class RustControlService {

    private final RestTemplate restTemplate;
    private final int timeoutMs = 4000; // 4s

    public RustControlService() {
        SimpleClientHttpRequestFactory rf = new SimpleClientHttpRequestFactory();
        rf.setConnectTimeout(timeoutMs);
        rf.setReadTimeout(timeoutMs);
        this.restTemplate = new RestTemplate(rf);
    }

    private String baseUrl() {
        return "http://127.0.0.1:" + AppConfig.rustPort;
    }

    // ping Rust health
    public String ping() {
        try {
            return restTemplate.getForObject(baseUrl() + "/health", String.class);
        } catch (Exception e) {
            return "ERROR: " + e.getMessage();
        }
    }

    // trigger optimize on Rust
    public boolean triggerOptimize() {
        String url = baseUrl() + "/optimize";
        try {
            ResponseEntity<String> resp = restTemplate.postForEntity(url, null, String.class);
            return resp.getStatusCode().is2xxSuccessful();
        } catch (ResourceAccessException | HttpServerErrorException e) {
            return false;
        } catch (Exception e) {
            return false;
        }
    }

    // trigger reload config
    public boolean triggerReload() {
        String url = baseUrl() + "/reload";
        try {
            ResponseEntity<String> resp = restTemplate.postForEntity(url, null, String.class);
            return resp.getStatusCode().is2xxSuccessful();
        } catch (Exception e) {
            return false;
        }
    }

    // trigger flush (write caches to disk / s3)
    public boolean triggerFlush() {
        String url = baseUrl() + "/flush";
        try {
            ResponseEntity<String> resp = restTemplate.postForEntity(url, null, String.class);
            return resp.getStatusCode().is2xxSuccessful();
        } catch (Exception e) {
            return false;
        }
    }

    // ask Rust to shutdown gracefully (Rust should handle restart via supervisor).
    public boolean triggerShutdown() {
        String url = baseUrl() + "/shutdown";
        try {
            ResponseEntity<String> resp = restTemplate.postForEntity(url, null, String.class);
            return resp.getStatusCode().is2xxSuccessful();
        } catch (Exception e) {
            return false;
        }
    }
}
