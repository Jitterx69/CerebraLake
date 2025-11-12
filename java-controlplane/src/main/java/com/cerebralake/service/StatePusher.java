package com.cerebralake.service;

import org.springframework.stereotype.Component;
import org.springframework.web.reactive.function.client.WebClient;
import reactor.core.publisher.Mono;

@Component
public class StatePusher {
    private final WebClient webClient;

    public StatePusher(WebClient.Builder builder) {
        this.webClient = builder.build();
    }

    public void pushState(String payload) {
        try {
            webClient.post()
                    .uri("http://localhost:3000")
                    .body(Mono.just(payload), String.class)
                    .retrieve()
                    .bodyToMono(String.class)
                    .doOnError(e -> System.err.println("Dashboard push failed: " + e.getMessage()))
                    .subscribe(r -> System.out.println("Dashboard acknowledged: " + r));
        } catch (Exception e) {
            System.err.println("Could not reach dashboard: " + e.getMessage());
        }
    }
}
