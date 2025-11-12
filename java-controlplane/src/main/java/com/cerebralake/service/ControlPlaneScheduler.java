package com.cerebralake.service;

import org.springframework.scheduling.annotation.Scheduled;
import org.springframework.stereotype.Component;
import org.springframework.beans.factory.annotation.Autowired;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

@Component
public class ControlPlaneScheduler {

    private static final Logger log = LoggerFactory.getLogger(ControlPlaneScheduler.class);

    @Autowired
    private RustControlService rustService;

    // every 1 minute, run optimize (cron expression adjustable)
    @Scheduled(cron = "${cerebralake.optimize-cron:0 */1 * * * *}")
    public void scheduledOptimize() {
        log.info("Scheduled optimize: invoking Rust optimizer");
        boolean ok = rustService.triggerOptimize();
        if (!ok) {
            log.warn("Scheduled optimize failed. Will attempt one retry.");
            boolean second = rustService.triggerOptimize();
            if (!second) {
                log.error("Scheduled optimize retry also failed.");
            } else {
                log.info("Scheduled optimize retry succeeded.");
            }
        } else {
            log.info("Scheduled optimize succeeded.");
        }
    }
}
