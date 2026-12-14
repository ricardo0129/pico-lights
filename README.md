# Pico Lights

For halloween and christmas I always setup some custom lights using some individually addressable LEDS. This year I decided to 
put it in a repository so I don't rewrite it every year. 

## Hardware

- Raspberry Pi Pico W/2W (to control the light strips)
- WS2812B LED Strip (or similar)
- Raspberry Pi 5 (to control the Pico Ws over wifi)

## Software

- [Embassy rs](https://github.com/embassy-rs/embassy)

## Getting Started

- node: pico microcontroller no_std rust code
- server: std rust coordinating any nodes connected to it
- crates: separates out shared code and also includes non-hardware dependend so its easier to test
