# How Fast is Actix Web with SQLite?

This repository contains a simple web application built with Actix Web and SQLite to demonstrate the performance of Actix Web when handling HTTP requests and interacting with a SQLite database.
The application provides endpoints to retrieve photo data stored in a SQLite database.

```bash
cargo run
```

Then, you can access the following endpoints:

- `GET /photos`: Retrieve all photos
- `GET /photos/{id}`: Retrieve a photo by its ID

> It took 0.044356 seconds or 44 milliseconds to fetch 5000 records from the SQLite database.

![Actix Web with SQLite Demo Screenshot](./Screenshot%202025-11-23%20at%2011.51.25 PM.png)
