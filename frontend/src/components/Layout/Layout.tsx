import { useState } from 'react';
import { Outlet } from 'react-router-dom';
import Header from './Header';
import Sidebar from './Sidebar';
import ErrorBoundary from './ErrorBoundary';

const Layout = () => {
  const [sidebarOpen, setSidebarOpen] = useState(false);

  return (
    <div className="min-h-screen bg-gray-50">
      <ErrorBoundary>
        {/* Desktop layout */}
        <div className="hidden md:flex md:flex-col">
          <Header />
          <div className="flex-1 flex">
            <main className="flex-1 p-6">
              <Outlet />
            </main>
          </div>
        </div>

        {/* Mobile layout */}
        <div className="md:hidden">
          <div className="flex flex-col h-screen">
            <div className="flex items-center justify-between h-16 px-4 bg-white shadow-sm border-b border-gray-200">
              <button
                onClick={() => setSidebarOpen(true)}
                className="text-gray-600 hover:text-gray-900 focus:outline-none focus:ring-2 focus:ring-primary-500"
                aria-label="Open menu"
              >
                <svg className="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 6h16M4 12h16M4 18h16" />
                </svg>
              </button>
              
              <div className="flex items-center space-x-2">
                <span className="text-2xl">🔥</span>
                <span className="text-lg font-bold text-gray-900">
                  Firefly Reports
                </span>
              </div>
              
              <div className="w-6" /> {/* Spacer for centering */}
            </div>

            <main className="flex-1 overflow-auto p-4">
              <Outlet />
            </main>
          </div>

          <Sidebar isOpen={sidebarOpen} onClose={() => setSidebarOpen(false)} />
        </div>
      </ErrorBoundary>
    </div>
  );
};

export default Layout;