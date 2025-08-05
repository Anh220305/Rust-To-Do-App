Rust to do app
A modern, beautiful todo list web application built with Rust using the Axum web framework.

## ✨ Features

- **Create** new todo items with title and optional description
- **Mark** todos as complete/incomplete
- **Delete** todos you no longer need
- **Beautiful UI** with modern gradient design
- **Responsive** layout that works on all devices
- **Fast** and memory-safe thanks to Rust

## 🛠️ Technologies Used

- **Rust** - Systems programming language
- **Axum** - Modern, ergonomic web framework
- **Askama** - Type-safe HTML templating
- **Tokio** - Async runtime
- **UUID** - Unique identifiers for todos
- **Chrono** - Date and time handling
- **Serde** - Serialization/deserialization

## Getting Started

### Prerequisites

- Rust (latest stable version)
- Cargo (comes with Rust)

### Installation & Running

1. **Clone the repository** (or you already have it):
   ```bash
   git clone <repository-url>
   cd Rust-To-Do-App
   ```

2. **Build the application**:
   ```bash
   cargo build
   ```

3. **Run the application**:
   ```bash
   cargo run
   ```

4. **Open your browser** and navigate to:
   ```
   http://127.0.0.1:3000
   ```

##  Usage

1. **Add a Todo**: Fill in the title (required) and description (optional) in the form at the top
2. **Mark Complete**: Click the "Mark Complete" button to mark a todo as done
3. **Mark Incomplete**: Click "Mark Incomplete" to undo completion
4. **Delete Todo**: Click the red "Delete" button to permanently remove a todo

## 📁 Project Structure

```
Rust-To-Do-App/
├── src/
│   ├── main.rs          # Application entry point and server setup
│   ├── models.rs        # Data structures (Todo, CreateTodo, UpdateTodo)
│   ├── store.rs         # In-memory data storage and operations
│   └── handlers.rs      # HTTP request handlers
├── templates/
│   ├── base.html        # Base HTML template with styling
│   └── index.html       # Main todo list page template
├── askama.toml          # Template engine configuration
├── Cargo.toml           # Dependencies and project metadata
├── Cargo.lock           # Locked dependency versions
└── README.md            # This file
```

## API Endpoints

- `GET /` - Display the todo list
- `POST /todos` - Create a new todo
- `POST /todos/:id/toggle` - Toggle completion status
- `POST /todos/:id/delete` - Delete a todo

## Data Storage

Currently uses **in-memory storage** - todos will be lost when the server restarts. Future versions could add:
- SQLite database persistence
- PostgreSQL for production use
- File-based storage
- Redis for caching

## Future Enhancements

- [ ] Persistent database storage
- [ ] User authentication and accounts
- [ ] Todo categories and tags
- [ ] Due dates and reminders
- [ ] Search and filtering
- [ ] API endpoints for mobile apps
- [ ] Real-time updates with WebSockets

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Test thoroughly
5. Submit a pull request

## License

This project is open source and available under the [MIT License](LICENSE).

---