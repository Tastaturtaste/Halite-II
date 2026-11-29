# Architecture: Website Backend

Status: proposed · Applies to: `website/backend` · Supersedes: none (see `Plan1.md` for the
original scope, `roadmap.md` for the product direction).

## 1. Purpose

This document defines the internal architecture of the Halite II website backend and the rules
that keep it testable as it grows. 
To achieve this, architectural rules are defined to ensure separation of concerns and loose coupling.

## 2. Principles

> **Functional core. Imperative shell.**

The guiding principle is to separate the implementation into a functional, pure, core and an impure shell.
The core implements all domain logic using pure, synchronous functions without performing any impure effects (accessing IO, randomness, time). 
Any effects the domain logic requires to be performed are instead requested to be performed on returning to the caller, together with the data necessecary to perform said effect.
Any states and state-transitions are encoded as explicit state-machines. 
This ensures that any given set of state and arguments always results in the same result, thus simplifying reasoning, testing, and caching. 
The shell handles IO (such as HTTP requests, random number generation, file-system accesses etc.), utilizes the core to apply the necessary domain logic, and performs the effects as requested by the core.
As an example, the core decides to persist some data (WHAT needs to happen), while the shell decides HOW to do this.
This separation divides the WHAT (core) from the HOW (shell). 
To reap the most benefit from this separation, the shell should be as thin as possible.


## 3. Crates

To this effect, the backend shall be split into (at least) three crates:
1. **core**: This library crate implements the core domain logic of the backend without side effects. 
All possible errors are exposed as types, internal panics are always the result of a bug in this crate. 
> **NOTE:** Using panicking operations internally is fine, IF invariants or previous checks ensure panics are never actually triggered at runtime.
2. **backend**: This application crate is a thin shell around the `core` crate. 
It provides all IO capabilities, drives the core, and serves the content. 
3. **api-types**: This library crate provides data types for communication with the frontend (Data Transfer Objects, DTOs). 
It does not provide any IO or domain functionality. 

## 4. Cross Dependencies

This section describes the dependencies between the crates making up the backend. 
It does not address 3rd party dependencies.

| crate     | depends-on      |
|-----------|-----------------|
| core      |                 |
| backend   | core, api-types |
| api-types |                 |