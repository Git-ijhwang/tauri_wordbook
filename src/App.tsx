import { BrowserRouter as Router, Routes, Route, Link } from "react-router-dom";
import AddWord from "./pages/AddWord";
import SearchWord from "./pages/SearchWord";
import WordList from "./pages/WordList";
import "./App.css";


function App()
{
  return (
    <Router>
      <div className="container">

        <nav className="nav">
          <Link to="/" className="nav-link">단어 추가</Link>
          <Link to="/search" className="nav-link">단어 검색</Link>
          <Link to="/list" className="nav-link">단어 목록</Link>
        </nav>

        <Routes>
          <Route path="/" element={<AddWord />}/>
          <Route path="/search" element={<SearchWord />}/>
          <Route path="/list" element={<WordList />}/>
        </Routes>

      </div>

    </Router>
  );
}

export default App;