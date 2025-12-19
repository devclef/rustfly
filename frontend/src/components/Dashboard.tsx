import { useState, useEffect } from 'react'
import axios from 'axios'

interface HealthStatus {
  status: string
  timestamp: string
}

const Dashboard = () => {
  const [healthStatus, setHealthStatus] = useState<HealthStatus | null>(null)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    const checkBackendHealth = async () => {
      try {
        const response = await axios.get('/api/health')
        setHealthStatus(response.data)
        setError(null)
      } catch (err) {
        setError('Failed to connect to backend service')
        console.error('Backend health check failed:', err)
      } finally {
        setLoading(false)
      }
    }

    checkBackendHealth()
  }, [])

  if (loading) {
    return (
      <div className="flex justify-center items-center h-64">
        <div className="loading-spinner"></div>
      </div>
    )
  }

  return (
    <div className="space-y-6">
      <div className="bg-white overflow-hidden shadow rounded-lg">
        <div className="px-4 py-5 sm:p-6">
          <h2 className="text-lg font-medium text-gray-900 mb-4">
            System Status
          </h2>
          
          {error ? (
            <div className="error-message">
              {error}
            </div>
          ) : healthStatus ? (
            <div className="success-message">
              Backend Status: {healthStatus.status}
              <br />
              Last Check: {new Date(healthStatus.timestamp).toLocaleString()}
            </div>
          ) : null}
        </div>
      </div>

      <div className="bg-white overflow-hidden shadow rounded-lg">
        <div className="px-4 py-5 sm:p-6">
          <h2 className="text-lg font-medium text-gray-900 mb-4">
            Welcome to Firefly III Reporting
          </h2>
          <p className="text-gray-600">
            This application provides enhanced reporting and visualization capabilities 
            for your Firefly III financial data. Configure your connection to get started.
          </p>
        </div>
      </div>
    </div>
  )
}

export default Dashboard